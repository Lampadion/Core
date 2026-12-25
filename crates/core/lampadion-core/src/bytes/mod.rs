// SPDX-FileCopyrightText: © 2026 Yalla Nkardaz
// SPDX-License-Identifier: MPL-2.0

//! Raw byte primitives, interning, and zero-allocation slicing utilities.

/// Byte-safe interning for raw byte identifiers and tokens.
pub mod interner;

/// Zero-allocation byte slicing and delimiter-splitting utilities.
pub mod slice;

/// Owned raw byte string type without UTF-8 validation invariants.
pub mod string;

pub use interner::{ByteInterner, Marker};
pub use slice::{
	MarkerIds, MarkerSlices, delimiter_table, rsplit_once_byte, split_bytes, split_bytes_any,
	split_bytes_table, split_once_byte,
};
pub use string::{ByteRange, U8String};
