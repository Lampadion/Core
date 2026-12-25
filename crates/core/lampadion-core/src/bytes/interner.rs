// SPDX-FileCopyrightText: © 2026 Yalla Nkardaz
// SPDX-License-Identifier: MPL-2.0

use std::hash::Hasher;

use rustc_hash::{FxBuildHasher, FxHashMap, FxHasher};
use smallvec::SmallVec;

use super::string::U8String;

/// Compact handle referencing an interned byte sequence inside a [`ByteInterner`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Marker(u32);

impl Marker {
	/// Returns the raw numeric identifier of this marker.
	#[must_use]
	#[inline]
	pub const fn as_u32(self) -> u32 {
		self.0
	}
}

/// Byte-safe interner backed by a single [`Vec<U8String>`] pool and an `FxHashMap` bucket index.
///
/// Unlike UTF-8-only interners, `ByteInterner` accepts arbitrary byte slices
/// without validity checks and returns compact 4-byte [`Marker`] handles.
/// Owned bytes live exclusively in `pool`; `index` stores 64-bit hashes mapped
/// to inline [`Marker`] buckets, resolving collisions by exact byte comparison.
///
/// Uses [`FxHasher`], which is non-cryptographic and not resistant to `HashDoS`;
/// use this type only for trusted or internal identifiers (for untrusted inputs,
/// prefer a seeded hasher such as `ahash` or `SipHash`).
#[derive(Debug, Default)]
pub struct ByteInterner {
	pool: Vec<U8String>,
	index: FxHashMap<u64, SmallVec<Marker, 1>>,
}

#[inline]
fn hash_bytes(bytes: &[u8]) -> u64 {
	let mut hasher = FxHasher::default();
	hasher.write(bytes);
	hasher.finish()
}

impl ByteInterner {
	/// Creates an empty interner without pre-allocating.
	#[must_use]
	#[inline]
	pub fn new() -> Self {
		Self::default()
	}

	/// Creates an empty interner with pre-allocated capacity for `capacity` unique entries.
	#[must_use]
	#[inline]
	pub fn with_capacity(capacity: usize) -> Self {
		Self {
			pool: Vec::with_capacity(capacity),
			index: FxHashMap::with_capacity_and_hasher(capacity, FxBuildHasher),
		}
	}

	#[inline]
	fn find_marker(&self, bytes: &[u8], hash: u64) -> Option<Marker> {
		let bucket = self.index.get(&hash)?;
		bucket
			.iter()
			.copied()
			.find(|&marker| self.resolve(marker) == Some(bytes))
	}

	/// Interns `bytes` and returns its [`Marker`], or `None` if the pool has reached `u32::MAX` entries.
	///
	/// Repeated inputs return the exact same [`Marker`] without allocating.
	#[must_use]
	#[inline]
	pub fn intern(&mut self, bytes: &[u8]) -> Option<Marker> {
		let hash = hash_bytes(bytes);
		if let Some(marker) = self.find_marker(bytes, hash) {
			return Some(marker);
		}

		let id = u32::try_from(self.pool.len()).ok()?;
		let marker = Marker(id);
		self.pool.push(U8String::from_slice(bytes));
		self.index.entry(hash).or_default().push(marker);
		Some(marker)
	}

	/// Looks up an already-interned byte slice without inserting it.
	#[must_use]
	#[inline]
	pub fn get(&self, bytes: &[u8]) -> Option<Marker> {
		let hash = hash_bytes(bytes);
		self.find_marker(bytes, hash)
	}

	/// Resolves a [`Marker`] back to its interned byte slice.
	#[must_use]
	#[inline]
	pub fn resolve(&self, marker: Marker) -> Option<&[u8]> {
		let idx = usize::try_from(marker.0).ok()?;
		self.pool.get(idx).map(U8String::as_bytes)
	}

	/// Returns the number of unique interned entries.
	#[must_use]
	#[inline]
	pub const fn len(&self) -> usize {
		self.pool.len()
	}

	/// Returns `true` if the interner holds no entries.
	#[must_use]
	#[inline]
	pub const fn is_empty(&self) -> bool {
		self.pool.is_empty()
	}

	/// Returns the allocated capacity of the backing byte pool.
	#[must_use]
	#[inline]
	pub const fn pool_capacity(&self) -> usize {
		self.pool.capacity()
	}

	/// Removes all interned entries while retaining allocated capacity for reuse.
	#[inline]
	pub fn clear(&mut self) {
		self.pool.clear();
		self.index.clear();
	}

	/// Releases excess allocated capacity from both the pool and the index.
	#[inline]
	pub fn shrink_to_fit(&mut self) {
		self.pool.shrink_to_fit();
		self.index.shrink_to_fit();
	}
}

#[cfg(test)]
mod tests {
	use smallvec::SmallVec;

	use super::{ByteInterner, Marker, hash_bytes};

	#[test]
	fn deduplicates_repeated_markers() {
		let mut interner = ByteInterner::with_capacity(4);
		let m1 = interner.intern(b"latin").expect("marker fits in u32");
		let m2 = interner.intern(b"acute").expect("marker fits in u32");
		let m3 = interner.intern(b"latin").expect("marker fits in u32");

		assert_eq!(m1, m3);
		assert_ne!(m1, m2);
		assert_eq!(interner.len(), 2);
		assert_eq!(interner.resolve(m1), Some(b"latin".as_slice()));
		assert_eq!(interner.resolve(m2), Some(b"acute".as_slice()));
	}

	#[test]
	fn accepts_arbitrary_non_utf8_bytes() {
		let mut interner = ByteInterner::new();
		let raw = [0xff, 0x00, 0xfe];
		let marker = interner.intern(&raw).expect("marker fits in u32");

		assert_eq!(interner.get(&raw), Some(marker));
		assert_eq!(interner.resolve(marker), Some(raw.as_slice()));
	}

	#[test]
	fn resolves_bucket_collisions_by_exact_bytes() {
		let mut interner = ByteInterner::new();
		let first = interner.intern(b"macron").expect("marker fits in u32");
		let second = interner.intern(b"cedilla").expect("marker fits in u32");

		let shared_hash = hash_bytes(b"macron");
		interner
			.index
			.insert(shared_hash, SmallVec::from([first, second]));

		assert_eq!(interner.find_marker(b"cedilla", shared_hash), Some(second));
		assert_eq!(interner.find_marker(b"unknown", shared_hash), None);
	}

	#[test]
	fn out_of_range_marker_returns_none() {
		let interner = ByteInterner::new();
		assert_eq!(interner.resolve(Marker(u32::MAX)), None);
	}

	#[test]
	fn clear_retains_capacity_and_shrink_releases_it() {
		let mut interner = ByteInterner::with_capacity(8);
		let _ = interner.intern(b"breve");
		let pool_cap = interner.pool_capacity();
		interner.clear();

		assert!(interner.is_empty());
		assert_eq!(interner.get(b"breve"), None);
		assert_eq!(interner.pool_capacity(), pool_cap);

		interner.shrink_to_fit();
		assert_eq!(interner.pool_capacity(), 0);
	}
}
