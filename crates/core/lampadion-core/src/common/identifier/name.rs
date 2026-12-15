// SPDX-FileCopyrightText: © 2026 Yalla Nkardaz
// SPDX-License-Identifier: MPL-2.0

use std::sync::Arc;

use super::IdentifierError;
use super::macros::impl_string_identifier;
use super::syntax::validate_simple;

#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Name(Arc<str>);

impl Name {
	/// Parses a simple name without a namespace.
	///
	/// # Errors
	///
	/// Returns an error if the value is empty or contains characters outside
	/// `a-z`, `0-9`, and `_`.
	pub fn parse(value: &str) -> Result<Self, IdentifierError> {
		validate_simple(value)?;

		Ok(Self(Arc::from(value)))
	}
}

impl_string_identifier!(Name);

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod tests {
	use super::*;
	use proptest::prelude::*;

	#[test]
	fn valid_names_are_accepted() {
		for value in ["a", "ef_mannaz", "germanic_runes", "x1", "_", "0"] {
			assert_eq!(Name::parse(value).unwrap().as_str(), value);
		}
	}

	#[test]
	fn invalid_names_report_position_and_character() {
		assert_eq!(Name::parse(""), Err(IdentifierError::Empty));
		assert_eq!(
			Name::parse("a-b"),
			Err(IdentifierError::InvalidChar { ch: '-', pos: 1 })
		);
		assert_eq!(
			Name::parse("Ab"),
			Err(IdentifierError::InvalidChar { ch: 'A', pos: 0 })
		);
		assert_eq!(
			Name::parse("a b"),
			Err(IdentifierError::InvalidChar { ch: ' ', pos: 1 })
		);
		assert_eq!(
			Name::parse("a${b}"),
			Err(IdentifierError::InvalidChar { ch: '$', pos: 1 })
		);
		assert_eq!(
			Name::parse("aé"),
			Err(IdentifierError::InvalidChar { ch: 'é', pos: 1 })
		);
	}

	#[test]
	fn a_colon_is_not_allowed_in_a_simple_name() {
		assert_eq!(
			Name::parse("a:b"),
			Err(IdentifierError::InvalidChar { ch: ':', pos: 1 })
		);
	}

	#[test]
	fn names_round_trip_through_ron() {
		let name: Name = ron::de::from_str("\"ef_mannaz\"").unwrap();

		assert_eq!(name.as_str(), "ef_mannaz");
		assert_eq!(ron::ser::to_string(&name).unwrap(), "\"ef_mannaz\"");
		assert!(ron::de::from_str::<Name>("\"Ef-Mannaz\"").is_err());
		assert!(ron::de::from_str::<Name>("\"\"").is_err());
	}

	#[test]
	fn equal_names_share_a_hash_key_with_str() {
		let mut map = std::collections::HashMap::new();

		map.insert(Name::parse("bind_a").unwrap(), 1);

		assert_eq!(map.get("bind_a"), Some(&1));
	}

	proptest! {
		#[test]
		fn any_string_of_the_base_alphabet_is_a_name(value in "[a-z0-9_]{1,40}") {
			let name = Name::parse(&value).unwrap();

			prop_assert_eq!(name.as_str(), value.as_str());
		}

		#[test]
		fn a_foreign_character_is_always_rejected(
			head in "[a-z0-9_]{0,8}",
			bad in "[^a-z0-9_]",
			tail in "[a-z0-9_]{0,8}",
		) {
			let value = format!("{head}{bad}{tail}");

			prop_assert!(Name::parse(&value).is_err());
		}

		#[test]
		fn parse_never_panics(value in ".*") {
			let _ = Name::parse(&value);
		}
	}
}
