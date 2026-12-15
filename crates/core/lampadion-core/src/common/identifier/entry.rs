// SPDX-FileCopyrightText: © 2026 Yalla Nkardaz
// SPDX-License-Identifier: MPL-2.0

use std::sync::Arc;

use super::IdentifierError;
use super::macros::impl_string_identifier;
use super::syntax::{split_namespace, validate_qualified};

#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct NormalizedEntryIdentifier(Arc<str>);

impl NormalizedEntryIdentifier {
	/// Parses a normalized entry identifier.
	///
	/// # Errors
	///
	/// Returns an error if the value is empty, has an invalid namespace, or
	/// contains characters outside the normalized identifier alphabet.
	pub fn parse(value: &str) -> Result<Self, IdentifierError> {
		validate_qualified(value, &[])?;

		Ok(Self(Arc::from(value)))
	}

	#[must_use]
	pub fn namespace(&self) -> Option<&str> {
		split_namespace(&self.0).0
	}

	#[must_use]
	pub fn local(&self) -> &str {
		split_namespace(&self.0).1
	}
}

impl_string_identifier!(NormalizedEntryIdentifier);

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod tests {
	use super::*;
	use proptest::prelude::*;

	#[test]
	fn namespaced_and_bare_identifiers_are_valid() {
		let namespaced = NormalizedEntryIdentifier::parse("latin:c_lig_ae_acute").unwrap();

		assert_eq!(namespaced.namespace(), Some("latin"));
		assert_eq!(namespaced.local(), "c_lig_ae_acute");

		let bare = NormalizedEntryIdentifier::parse("c_let_a").unwrap();

		assert_eq!(bare.namespace(), None);
		assert_eq!(bare.local(), "c_let_a");
	}

	#[test]
	fn unnormalized_spellings_are_rejected() {
		assert_eq!(
			NormalizedEntryIdentifier::parse("c-let-a"),
			Err(IdentifierError::InvalidChar { ch: '-', pos: 1 })
		);
		assert_eq!(
			NormalizedEntryIdentifier::parse("latin:c_lig_ae+acute"),
			Err(IdentifierError::InvalidChar { ch: '+', pos: 14 })
		);
		assert_eq!(
			NormalizedEntryIdentifier::parse("rune_!_ansuz"),
			Err(IdentifierError::InvalidChar { ch: '!', pos: 5 })
		);
	}

	#[test]
	fn structural_errors_are_reported() {
		assert_eq!(
			NormalizedEntryIdentifier::parse(""),
			Err(IdentifierError::Empty)
		);
		assert_eq!(
			NormalizedEntryIdentifier::parse("a:b:c"),
			Err(IdentifierError::ExtraColon { pos: 3 })
		);
		assert_eq!(
			NormalizedEntryIdentifier::parse(":a"),
			Err(IdentifierError::EmptyNamespace)
		);
		assert_eq!(
			NormalizedEntryIdentifier::parse("a:"),
			Err(IdentifierError::EmptyLocalPart)
		);
	}

	#[test]
	fn identifiers_without_and_with_namespace_are_different_keys() {
		let bare = NormalizedEntryIdentifier::parse("c_let_a").unwrap();
		let namespaced = NormalizedEntryIdentifier::parse("latin:c_let_a").unwrap();

		assert_ne!(bare, namespaced);
	}

	#[test]
	fn lookup_by_str_does_not_need_an_owned_key() {
		let mut store = std::collections::HashMap::new();

		store.insert(
			NormalizedEntryIdentifier::parse("latin:c_let_a").unwrap(),
			1,
		);

		assert_eq!(store.get("latin:c_let_a"), Some(&1));
		assert_eq!(store.get("latin:c-let-a"), None);
	}

	#[test]
	fn ron_round_trip_validates() {
		let id: NormalizedEntryIdentifier = ron::de::from_str("\"latin:c_let_a\"").unwrap();

		assert_eq!(ron::ser::to_string(&id).unwrap(), "\"latin:c_let_a\"");
		assert!(ron::de::from_str::<NormalizedEntryIdentifier>("\"latin:c-let-a\"").is_err());
	}

	proptest! {
		#[test]
		fn any_valid_shape_is_accepted_and_splits_back(
			namespace in proptest::option::of("[a-z0-9_]{1,12}"),
			local in "[a-z0-9_]{1,24}",
		) {
			let value = namespace.as_ref().map_or_else(
				|| local.clone(),
				|namespace| format!("{namespace}:{local}"),
			);
			let id = NormalizedEntryIdentifier::parse(&value).unwrap();

			prop_assert_eq!(id.as_str(), value.as_str());
			prop_assert_eq!(id.namespace(), namespace.as_deref());
			prop_assert_eq!(id.local(), local.as_str());
		}

		#[test]
		fn two_separators_are_always_rejected(
			a in "[a-z0-9_]{1,6}",
			b in "[a-z0-9_]{1,6}",
			c in "[a-z0-9_]{1,6}",
		) {
			let value = format!("{a}:{b}:{c}");

			prop_assert!(NormalizedEntryIdentifier::parse(&value).is_err());
		}

		#[test]
		fn parse_never_panics(value in ".*") {
			let _ = NormalizedEntryIdentifier::parse(&value);
		}
	}
}
