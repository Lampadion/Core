// SPDX-FileCopyrightText: © 2026 Yalla Nkardaz
// SPDX-License-Identifier: MPL-2.0

//! Shared identifier syntax.
//!
//! The base alphabet is `a–z`, `0–9` and `_`. Upper case is not allowed so that
//! two spellings of one name can never become two different keys.

use super::IdentifierError;

#[inline]
#[must_use]
const fn is_base_char(ch: char) -> bool {
	matches!(ch, 'a'..='z' | '0'..='9' | '_')
}

fn check_chars(
	value: &str,
	offset: usize,
	extra: &[char],
	qualified: bool,
) -> Result<(), IdentifierError> {
	for (index, ch) in value.char_indices() {
		if is_base_char(ch) || extra.contains(&ch) {
			continue;
		}

		let pos = offset + index;

		return Err(if qualified && ch == ':' {
			IdentifierError::ExtraColon { pos }
		} else {
			IdentifierError::InvalidChar { ch, pos }
		});
	}

	Ok(())
}

#[inline]
#[must_use]
pub fn split_namespace(value: &str) -> (Option<&str>, &str, usize) {
	value.find(':').map_or((None, value, 0), |index| {
		(Some(&value[..index]), &value[index + 1..], index + 1)
	})
}

pub(super) fn validate_simple(value: &str) -> Result<(), IdentifierError> {
	if value.is_empty() {
		return Err(IdentifierError::Empty);
	}

	check_chars(value, 0, &[], false)
}

/// Validates an optionally namespaced identifier.
///
/// `local_extra` lists additional characters accepted in the local part.
///
/// # Errors
///
/// Returns an error if the value or either part is empty, more than one
/// namespace separator is present, or a character is not allowed in its part.
pub fn validate_qualified(value: &str, local_extra: &[char]) -> Result<(), IdentifierError> {
	if value.is_empty() {
		return Err(IdentifierError::Empty);
	}

	let (namespace, local, local_offset) = split_namespace(value);

	if let Some(namespace) = namespace {
		if namespace.is_empty() {
			return Err(IdentifierError::EmptyNamespace);
		}

		check_chars(namespace, 0, &[], true)?;
	}

	if local.is_empty() {
		return Err(IdentifierError::EmptyLocalPart);
	}

	check_chars(local, local_offset, local_extra, true)
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn qualified_validation_splits_at_the_first_colon() {
		assert_eq!(validate_qualified("a:b", &[]), Ok(()));
		assert_eq!(validate_qualified("", &[]), Err(IdentifierError::Empty));
		assert_eq!(
			validate_qualified(":b", &[]),
			Err(IdentifierError::EmptyNamespace)
		);
		assert_eq!(
			validate_qualified("a:", &[]),
			Err(IdentifierError::EmptyLocalPart)
		);
		assert_eq!(
			validate_qualified("a:b:c", &[]),
			Err(IdentifierError::ExtraColon { pos: 3 })
		);
		assert_eq!(validate_qualified("a:b-c", &['-']), Ok(()));
		assert_eq!(
			validate_qualified("a-b:c", &['-']),
			Err(IdentifierError::InvalidChar { ch: '-', pos: 1 })
		);
	}
}
