// SPDX-FileCopyrightText: © 2026 Yalla Nkardaz
// SPDX-License-Identifier: MPL-2.0

use smallvec::SmallVec;

use super::interner::Marker;

/// Inline-friendly list of borrowed byte slices (up to 8 entries without heap allocation).
pub type MarkerSlices<'a> = SmallVec<&'a [u8], 8>;

/// Inline-friendly list of interned [`Marker`] handles (up to 8 entries without heap allocation).
pub type MarkerIds = SmallVec<Marker, 8>;

/// Builds a full-byte lookup table for O(1) delimiter checks without `unsafe`.
#[must_use]
#[inline]
pub const fn delimiter_table(delimiters: &[u8]) -> [bool; 256] {
	let mut table = [false; 256];
	let mut i = 0;
	while i < delimiters.len() {
		table[delimiters[i] as usize] = true;
		i += 1;
	}
	table
}

/// Splits `input` on a single delimiter byte into borrowed slices without copying bytes.
///
/// Empty segments between consecutive delimiters are skipped.
#[must_use]
#[inline]
pub fn split_bytes(input: &[u8], delimiter: u8) -> MarkerSlices<'_> {
	input
		.split(|&b| b == delimiter)
		.filter(|segment| !segment.is_empty())
		.collect()
}

/// Splits `input` on any byte present in `delimiters` into borrowed slices without copying bytes.
///
/// Empty segments between consecutive delimiters are skipped.
#[must_use]
#[inline]
pub fn split_bytes_any<'a>(input: &'a [u8], delimiters: &[u8]) -> MarkerSlices<'a> {
	let table = delimiter_table(delimiters);
	split_bytes_table(input, &table)
}

/// Splits `input` using a precomputed byte lookup table into borrowed slices without copying.
///
/// Empty segments between consecutive delimiters are skipped.
#[must_use]
#[inline]
pub fn split_bytes_table<'a>(input: &'a [u8], table: &[bool; 256]) -> MarkerSlices<'a> {
	input
		.split(|&b| table[b as usize])
		.filter(|segment| !segment.is_empty())
		.collect()
}

/// Splits `input` at the first occurrence of `delimiter`, returning prefix and suffix.
#[must_use]
#[inline]
pub fn split_once_byte(input: &[u8], delimiter: u8) -> Option<(&[u8], &[u8])> {
	let idx = input.iter().position(|&b| b == delimiter)?;
	Some((&input[..idx], &input[idx + 1..]))
}

/// Splits `input` at the last occurrence of `delimiter`, returning prefix and suffix.
#[must_use]
#[inline]
pub fn rsplit_once_byte(input: &[u8], delimiter: u8) -> Option<(&[u8], &[u8])> {
	let idx = input.iter().rposition(|&b| b == delimiter)?;
	Some((&input[..idx], &input[idx + 1..]))
}

#[cfg(test)]
mod tests {
	use super::{
		delimiter_table, rsplit_once_byte, split_bytes, split_bytes_any, split_bytes_table,
		split_once_byte,
	};

	#[test]
	fn splits_on_single_delimiter_without_empty_parts() {
		let parts = split_bytes(b"c-let--a-breve-", b'-');
		let expected: [&[u8]; 4] = [b"c", b"let", b"a", b"breve"];
		assert_eq!(parts.as_ref(), expected.as_slice());
		assert!(!parts.spilled());
	}

	#[test]
	fn splits_on_multiple_delimiters_inline() {
		let parts = split_bytes_any(b"latin:c-let-a+breve+acute", b":-+");
		let expected: [&[u8]; 6] = [b"latin", b"c", b"let", b"a", b"breve", b"acute"];
		assert_eq!(parts.as_ref(), expected.as_slice());
		assert!(!parts.spilled());
	}

	#[test]
	fn splits_with_precomputed_table_including_high_bytes() {
		const TABLE: [bool; 256] = delimiter_table(b":-+\xff");
		let parts = split_bytes_table(b"a-b\xffc+d", &TABLE);
		let expected: [&[u8]; 4] = [b"a", b"b", b"c", b"d"];
		assert_eq!(parts.as_ref(), expected.as_slice());
		assert!(!parts.spilled());
	}

	#[test]
	fn spills_gracefully_above_inline_capacity() {
		let parts = split_bytes(b"1-2-3-4-5-6-7-8-9-10-11-12", b'-');
		assert_eq!(parts.as_ref().len(), 12);
		assert!(parts.spilled());
	}

	#[test]
	fn splits_once_from_left_and_right() {
		assert_eq!(
			split_once_byte(b"latin:c:let", b':'),
			Some((b"latin".as_slice(), b"c:let".as_slice()))
		);
		assert_eq!(
			rsplit_once_byte(b"latin:c:let", b':'),
			Some((b"latin:c".as_slice(), b"let".as_slice()))
		);
		assert_eq!(split_once_byte(b"latin", b':'), None);
	}
}
