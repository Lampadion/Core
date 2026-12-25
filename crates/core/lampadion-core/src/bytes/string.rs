// SPDX-FileCopyrightText: © 2026 Yalla Nkardaz
// SPDX-License-Identifier: MPL-2.0

use std::borrow::Borrow;
use std::fmt;
use std::ops::{Range, RangeFrom, RangeFull, RangeInclusive, RangeTo, RangeToInclusive};

/// An owned byte string optimized for raw byte processing without UTF-8 checks.
///
/// Unlike [`String`], `U8String` imposes no UTF-8 validity invariant, so
/// construction, slicing, and mutation operate directly on byte slices (`&[u8]`)
/// with zero Unicode boundary checks.
#[derive(Clone, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct U8String {
	bytes: Vec<u8>,
}

impl U8String {
	/// Creates an empty byte string without allocating.
	#[must_use]
	#[inline]
	pub const fn new() -> Self {
		Self { bytes: Vec::new() }
	}

	/// Creates an empty byte string with at least the specified capacity.
	#[must_use]
	#[inline]
	pub fn with_capacity(capacity: usize) -> Self {
		Self {
			bytes: Vec::with_capacity(capacity),
		}
	}

	/// Creates a byte string directly from an owned byte vector.
	#[must_use]
	#[inline]
	pub const fn from_vec(bytes: Vec<u8>) -> Self {
		Self { bytes }
	}

	/// Creates a byte string by copying the provided byte slice.
	#[must_use]
	#[inline]
	pub fn from_slice(bytes: &[u8]) -> Self {
		Self {
			bytes: bytes.to_vec(),
		}
	}

	/// Returns the contents as a byte slice.
	#[must_use]
	#[inline]
	pub fn as_bytes(&self) -> &[u8] {
		&self.bytes
	}

	/// Returns the contents as a mutable byte slice.
	#[inline]
	pub fn as_bytes_mut(&mut self) -> &mut [u8] {
		&mut self.bytes
	}

	/// Consumes the byte string and returns the underlying byte vector.
	#[must_use]
	#[inline]
	pub fn into_bytes(self) -> Vec<u8> {
		self.bytes
	}

	/// Returns an iterator over the bytes.
	#[inline]
	pub fn iter(&self) -> std::slice::Iter<'_, u8> {
		self.bytes.iter()
	}

	/// Returns a mutable iterator over the bytes.
	#[inline]
	pub fn iter_mut(&mut self) -> std::slice::IterMut<'_, u8> {
		self.bytes.iter_mut()
	}

	/// Returns the number of bytes.
	#[must_use]
	#[inline]
	pub const fn len(&self) -> usize {
		self.bytes.len()
	}

	/// Returns `true` if the byte string contains no bytes.
	#[must_use]
	#[inline]
	pub const fn is_empty(&self) -> bool {
		self.bytes.is_empty()
	}

	/// Returns the allocated byte capacity.
	#[must_use]
	#[inline]
	pub const fn capacity(&self) -> usize {
		self.bytes.capacity()
	}

	/// Reserves capacity for at least `additional` more bytes.
	#[inline]
	pub fn reserve(&mut self, additional: usize) {
		self.bytes.reserve(additional);
	}

	/// Reserves capacity for at least `additional` more bytes without panicking
	/// on allocation failure.
	#[inline]
	pub fn try_reserve(&mut self, additional: usize) -> Result<(), std::collections::TryReserveError> {
		self.bytes.try_reserve(additional)
	}

	/// Shrinks the capacity of the buffer as much as possible.
	#[inline]
	pub fn shrink_to_fit(&mut self) {
		self.bytes.shrink_to_fit();
	}

	/// Appends a single byte.
	#[inline]
	pub fn push(&mut self, byte: u8) {
		self.bytes.push(byte);
	}

	/// Appends all bytes from the slice.
	#[inline]
	pub fn push_slice(&mut self, slice: &[u8]) {
		self.bytes.extend_from_slice(slice);
	}

	/// Appends all bytes from a string slice without re-validating UTF-8.
	#[inline]
	pub fn push_str(&mut self, value: &str) {
		self.bytes.extend_from_slice(value.as_bytes());
	}

	/// Removes the last byte and returns it, or `None` if empty.
	#[inline]
	pub fn pop(&mut self) -> Option<u8> {
		self.bytes.pop()
	}

	/// Removes all contents while retaining allocated capacity for reuse.
	#[inline]
	pub fn clear(&mut self) {
		self.bytes.clear();
	}

	/// Shortens the byte string to `new_len` bytes.
	///
	/// If `new_len` is greater than or equal to the current length, this has no effect.
	#[inline]
	pub fn truncate(&mut self, new_len: usize) {
		self.bytes.truncate(new_len);
	}

	/// Returns the byte at the given index, or `None` if out of bounds.
	#[must_use]
	#[inline]
	pub fn get_byte(&self, index: usize) -> Option<u8> {
		self.bytes.get(index).copied()
	}

	/// Returns a subslice for the specified byte range, or `None` if out of bounds.
	#[must_use]
	#[inline]
	pub fn get<R>(&self, range: R) -> Option<&[u8]>
	where
		R: ByteRange,
	{
		range.slice_bytes(&self.bytes)
	}

	/// Splits the slice into two at the given byte index, returning `None` if out of bounds.
	#[must_use]
	#[inline]
	pub fn split_at_checked(&self, mid: usize) -> Option<(&[u8], &[u8])> {
		self.bytes.split_at_checked(mid)
	}

	/// Returns `true` if the byte string starts with the given prefix bytes.
	#[must_use]
	#[inline]
	pub fn starts_with(&self, prefix: &[u8]) -> bool {
		self.bytes.starts_with(prefix)
	}

	/// Returns `true` if the byte string ends with the given suffix bytes.
	#[must_use]
	#[inline]
	pub fn ends_with(&self, suffix: &[u8]) -> bool {
		self.bytes.ends_with(suffix)
	}

	/// Converts the contents to a UTF-8 string slice if they are valid UTF-8.
	#[inline]
	pub fn to_str(&self) -> Result<&str, std::str::Utf8Error> {
		std::str::from_utf8(&self.bytes)
	}
}

/// Sealed helper trait for safe byte range slicing without panicking.
mod sealed {
	pub trait Sealed {}
}

/// Byte range accepted by [`U8String::get`].
pub trait ByteRange: sealed::Sealed {
	/// Slices `bytes` safely, returning `None` if the range is out of bounds.
	fn slice_bytes(self, bytes: &[u8]) -> Option<&[u8]>;
}

impl sealed::Sealed for Range<usize> {}
impl ByteRange for Range<usize> {
	#[inline]
	fn slice_bytes(self, bytes: &[u8]) -> Option<&[u8]> {
		bytes.get(self)
	}
}

impl sealed::Sealed for RangeFrom<usize> {}
impl ByteRange for RangeFrom<usize> {
	#[inline]
	fn slice_bytes(self, bytes: &[u8]) -> Option<&[u8]> {
		bytes.get(self)
	}
}

impl sealed::Sealed for RangeTo<usize> {}
impl ByteRange for RangeTo<usize> {
	#[inline]
	fn slice_bytes(self, bytes: &[u8]) -> Option<&[u8]> {
		bytes.get(self)
	}
}

impl sealed::Sealed for RangeFull {}
impl ByteRange for RangeFull {
	#[inline]
	fn slice_bytes(self, bytes: &[u8]) -> Option<&[u8]> {
		Some(bytes)
	}
}

impl sealed::Sealed for RangeInclusive<usize> {}
impl ByteRange for RangeInclusive<usize> {
	#[inline]
	fn slice_bytes(self, bytes: &[u8]) -> Option<&[u8]> {
		bytes.get(self)
	}
}

impl sealed::Sealed for RangeToInclusive<usize> {}
impl ByteRange for RangeToInclusive<usize> {
	#[inline]
	fn slice_bytes(self, bytes: &[u8]) -> Option<&[u8]> {
		bytes.get(self)
	}
}

impl From<Vec<u8>> for U8String {
	#[inline]
	fn from(bytes: Vec<u8>) -> Self {
		Self::from_vec(bytes)
	}
}

impl From<&[u8]> for U8String {
	#[inline]
	fn from(bytes: &[u8]) -> Self {
		Self::from_slice(bytes)
	}
}

impl From<&str> for U8String {
	#[inline]
	fn from(value: &str) -> Self {
		Self::from_slice(value.as_bytes())
	}
}

impl From<String> for U8String {
	#[inline]
	fn from(value: String) -> Self {
		Self::from_vec(value.into_bytes())
	}
}

impl From<U8String> for Vec<u8> {
	#[inline]
	fn from(value: U8String) -> Self {
		value.into_bytes()
	}
}

impl AsRef<[u8]> for U8String {
	#[inline]
	fn as_ref(&self) -> &[u8] {
		self.as_bytes()
	}
}

impl AsMut<[u8]> for U8String {
	#[inline]
	fn as_mut(&mut self) -> &mut [u8] {
		self.as_bytes_mut()
	}
}

impl Borrow<[u8]> for U8String {
	#[inline]
	fn borrow(&self) -> &[u8] {
		self.as_bytes()
	}
}

impl Extend<u8> for U8String {
	#[inline]
	fn extend<I: IntoIterator<Item = u8>>(&mut self, iter: I) {
		self.bytes.extend(iter);
	}
}

impl FromIterator<u8> for U8String {
	#[inline]
	fn from_iter<I: IntoIterator<Item = u8>>(iter: I) -> Self {
		Self {
			bytes: iter.into_iter().collect(),
		}
	}
}

impl TryFrom<U8String> for String {
	type Error = std::string::FromUtf8Error;

	#[inline]
	fn try_from(value: U8String) -> Result<Self, Self::Error> {
		Self::from_utf8(value.into_bytes())
	}
}

impl IntoIterator for U8String {
	type Item = u8;
	type IntoIter = std::vec::IntoIter<u8>;

	#[inline]
	fn into_iter(self) -> Self::IntoIter {
		self.bytes.into_iter()
	}
}

impl<'a> IntoIterator for &'a U8String {
	type Item = &'a u8;
	type IntoIter = std::slice::Iter<'a, u8>;

	#[inline]
	fn into_iter(self) -> Self::IntoIter {
		self.iter()
	}
}

impl<'a> IntoIterator for &'a mut U8String {
	type Item = &'a mut u8;
	type IntoIter = std::slice::IterMut<'a, u8>;

	#[inline]
	fn into_iter(self) -> Self::IntoIter {
		self.iter_mut()
	}
}

impl fmt::Debug for U8String {
	#[inline]
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		match std::str::from_utf8(&self.bytes) {
			Ok(text) => f.debug_tuple("U8String").field(&text).finish(),
			Err(_) => f.debug_tuple("U8String").field(&self.bytes).finish(),
		}
	}
}

#[cfg(test)]
mod tests {
	use super::U8String;

	#[test]
	fn accepts_arbitrary_bytes_and_slices_safely() {
		let mut buf = U8String::with_capacity(8);
		buf.push_slice(b"abc");
		buf.push(0xff);

		assert_eq!(buf.len(), 4);
		assert_eq!(buf.get(0..3), Some(b"abc".as_slice()));
		assert_eq!(buf.get(3..4), Some([0xff].as_slice()));
		assert_eq!(buf.get(0..10), None);
		assert!(buf.to_str().is_err());
	}

	#[test]
	fn clear_reuses_capacity() {
		let mut buf = U8String::from(b"hello world".as_slice());
		let cap = buf.capacity();
		buf.clear();

		assert!(buf.is_empty());
		assert_eq!(buf.capacity(), cap);
	}

	#[test]
	fn split_and_prefix_suffix_work_on_bytes() {
		let buf = U8String::from("header:payload");
		assert!(buf.starts_with(b"header:"));
		assert!(buf.ends_with(b"payload"));
		assert_eq!(
			buf.split_at_checked(7),
			Some((b"header:".as_slice(), b"payload".as_slice()))
		);
		assert_eq!(buf.split_at_checked(99), None);
	}

	#[test]
	fn iter_and_iter_mut_yield_bytes() {
		let mut buf = U8String::from(b"abc".as_slice());
		let collected: Vec<u8> = buf.iter().copied().collect();
		assert_eq!(collected, b"abc");

		for byte in &mut buf {
			*byte = byte.to_ascii_uppercase();
		}
		assert_eq!(buf.as_bytes(), b"ABC");
	}

	#[test]
	fn try_from_u8_string_to_string_transfers_ownership() {
		let valid = U8String::from("utf8");
		let text = String::try_from(valid);
		assert_eq!(text.as_deref(), Ok("utf8"));

		let invalid = U8String::from(vec![0xff]);
		let err = String::try_from(invalid).expect_err("invalid UTF-8 must fail");
		assert_eq!(err.into_bytes(), vec![0xff]);
	}
}
