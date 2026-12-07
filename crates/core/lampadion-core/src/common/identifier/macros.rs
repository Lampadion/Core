// SPDX-FileCopyrightText: © 2026 Yalla Nkardaz
// SPDX-License-Identifier: MPL-2.0

macro_rules! impl_string_identifier {
	($ty:ident) => {
		$crate::common::identifier::macros::impl_string_identifier_traits!($ty);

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
			type Err = $crate::common::identifier::IdentifierError;

			fn from_str(value: &str) -> Result<Self, Self::Err> {
				Self::parse(value)
			}
		}

		impl ::std::convert::TryFrom<&str> for $ty {
			type Error = $crate::common::identifier::IdentifierError;

			fn try_from(value: &str) -> Result<Self, Self::Error> {
				Self::parse(value)
			}
		}

		impl ::std::convert::TryFrom<::std::string::String> for $ty {
			type Error = $crate::common::identifier::IdentifierError;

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
