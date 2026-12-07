// SPDX-FileCopyrightText: © 2026 Yalla Nkardaz
// SPDX-License-Identifier: MPL-2.0

//! Shared building blocks of registry identifiers: the error type, the
//! validation helpers and the plain [`Name`] identifier.
//!
//! The base alphabet is `a–z`, `0–9` and `_`. Upper case is not allowed so that
//! two spellings of one name can never become two different keys.

use std::sync::Arc;

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum IdentifierError {
	#[error("identifier is empty")]
	Empty,
	#[error("invalid character {ch:?} at byte {pos}")]
	InvalidChar { ch: char, pos: usize },
	#[error("more than one namespace separator, second one at byte {pos}")]
	ExtraColon { pos: usize },
	#[error("namespace is empty")]
	EmptyNamespace,
	#[error("local part is empty")]
	EmptyLocalPart,
	#[error("empty part at byte {pos}")]
	EmptyPart { pos: usize },
	#[error("skip marker `!` must be a whole identifier part (byte {pos})")]
	MisplacedSkipMarker { pos: usize },
}

#[inline]
#[must_use]
pub(crate) const fn is_base_char(ch: char) -> bool {
	matches!(ch, 'a'..='z' | '0'..='9' | '_')
}

fn check_chars(value: &str, offset: usize, extra: &[char], qualified: bool) -> Result<(), IdentifierError> {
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
pub(crate) fn split_namespace(value: &str) -> (Option<&str>, &str, usize) {
	value.find(':').map_or((None, value, 0), |index| {
		(Some(&value[..index]), &value[index + 1..], index + 1)
	})
}

pub(crate) fn validate_simple(value: &str) -> Result<(), IdentifierError> {
	if value.is_empty() {
		return Err(IdentifierError::Empty);
	}

	check_chars(value, 0, &[], false)
}

pub(crate) fn validate_qualified(value: &str, local_extra: &[char]) -> Result<(), IdentifierError> {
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

macro_rules! impl_string_identifier {
	($ty:ident) => {
		$crate::registries::identifiers::common::impl_string_identifier_traits!($ty);

		impl ::serde::Serialize for $ty {
			fn serialize<S: ::serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
				serializer.serialize_str(&self.0)
			}
		}

		impl<'de> ::serde::Deserialize<'de> for $ty {
			fn deserialize<D: ::serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
				let value = <::std::string::String as ::serde::Deserialize>::deserialize(deserializer)?;

				Self::parse(&value).map_err(<D::Error as ::serde::de::Error>::custom)
			}
		}
	};
	($ty:ident, newtype = $name:literal) => {
		$crate::registries::identifiers::common::impl_string_identifier_traits!($ty);

		impl ::serde::Serialize for $ty {
			fn serialize<S: ::serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
				serializer.serialize_newtype_struct($name, &*self.0)
			}
		}

		impl<'de> ::serde::Deserialize<'de> for $ty {
			fn deserialize<D: ::serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
				#[derive(::serde::Deserialize)]
				#[serde(rename = $name)]
				struct Raw(::std::string::String);

				let Raw(value) = <Raw as ::serde::Deserialize>::deserialize(deserializer)?;

				Self::parse(&value).map_err(<D::Error as ::serde::de::Error>::custom)
			}
		}
	};
}

macro_rules! impl_string_identifier_traits {
	($ty:ident) => {
		impl $ty {
			#[inline]
			#[must_use]
			pub fn as_str(&self) -> &str {
				&self.0
			}
		}

		impl ::std::convert::AsRef<str> for $ty {
			#[inline]
			fn as_ref(&self) -> &str {
				&self.0
			}
		}

		impl ::std::borrow::Borrow<str> for $ty {
			#[inline]
			fn borrow(&self) -> &str {
				&self.0
			}
		}

		impl ::std::fmt::Display for $ty {
			fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
				f.write_str(&self.0)
			}
		}

		impl ::std::str::FromStr for $ty {
			type Err = $crate::registries::identifiers::common::IdentifierError;

			fn from_str(value: &str) -> Result<Self, Self::Err> {
				Self::parse(value)
			}
		}

		impl ::std::convert::TryFrom<&str> for $ty {
			type Error = $crate::registries::identifiers::common::IdentifierError;

			fn try_from(value: &str) -> Result<Self, Self::Error> {
				Self::parse(value)
			}
		}

		impl ::std::convert::TryFrom<::std::string::String> for $ty {
			type Error = $crate::registries::identifiers::common::IdentifierError;

			fn try_from(value: ::std::string::String) -> Result<Self, Self::Error> {
				Self::parse(&value)
			}
		}

		impl ::std::convert::From<$ty> for ::std::string::String {
			fn from(value: $ty) -> Self {
				::std::string::String::from(&*value.0)
			}
		}
	};
}

pub(crate) use impl_string_identifier;
pub(crate) use impl_string_identifier_traits;

#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Name(Arc<str>);

impl Name {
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
		assert_eq!(Name::parse("a-b"), Err(IdentifierError::InvalidChar { ch: '-', pos: 1 }));
		assert_eq!(Name::parse("Ab"), Err(IdentifierError::InvalidChar { ch: 'A', pos: 0 }));
		assert_eq!(Name::parse("a b"), Err(IdentifierError::InvalidChar { ch: ' ', pos: 1 }));
		assert_eq!(Name::parse("a${b}"), Err(IdentifierError::InvalidChar { ch: '$', pos: 1 }));
		assert_eq!(Name::parse("aé"), Err(IdentifierError::InvalidChar { ch: 'é', pos: 1 }));
	}

	#[test]
	fn a_colon_is_not_allowed_in_a_simple_name() {
		assert_eq!(Name::parse("a:b"), Err(IdentifierError::InvalidChar { ch: ':', pos: 1 }));
	}

	#[test]
	fn qualified_validation_splits_at_the_first_colon() {
		assert_eq!(validate_qualified("a:b", &[]), Ok(()));
		assert_eq!(validate_qualified("", &[]), Err(IdentifierError::Empty));
		assert_eq!(validate_qualified(":b", &[]), Err(IdentifierError::EmptyNamespace));
		assert_eq!(validate_qualified("a:", &[]), Err(IdentifierError::EmptyLocalPart));
		assert_eq!(validate_qualified("a:b:c", &[]), Err(IdentifierError::ExtraColon { pos: 3 }));
		assert_eq!(validate_qualified("a:b-c", &['-']), Ok(()));
		assert_eq!(
			validate_qualified("a-b:c", &['-']),
			Err(IdentifierError::InvalidChar { ch: '-', pos: 1 })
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
