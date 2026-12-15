// SPDX-FileCopyrightText: © 2026 Yalla Nkardaz
// SPDX-License-Identifier: MPL-2.0

use std::borrow::Cow;

use lampadion_core::common::identifier::{
	IdentifierError, NormalizedEntryIdentifier, split_namespace, validate_qualified,
};

const SKIP_MARKER: &str = "!";

const SEPARATORS: [char; 2] = ['-', '+'];

#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct RegistryStrID(Box<str>);

impl RegistryStrID {
	/// Parses an entry identifier in the author's registry-string form.
	///
	/// # Errors
	///
	/// Returns an error if the value violates the qualified identifier syntax,
	/// contains empty parts, or misplaces the `!` skip marker.
	pub fn parse(value: &str) -> Result<Self, IdentifierError> {
		validate_qualified(value, &['-', '+', '!'])?;

		let (_, local, offset) = split_namespace(value);

		validate_structure(local, offset)?;

		Ok(Self(Box::from(value)))
	}

	#[must_use]
	pub fn is_normalized(&self) -> bool {
		!split_namespace(&self.0).1.contains(['-', '+', '!'])
	}

	#[must_use]
	pub fn normalized_str(&self) -> Cow<'_, str> {
		if self.is_normalized() {
			return Cow::Borrowed(&self.0);
		}

		let mut buffer = String::with_capacity(self.0.len());

		self.normalize_into(&mut buffer);

		Cow::Owned(buffer)
	}

	pub fn normalize_into(&self, out: &mut String) {
		out.clear();

		let (namespace, local, _) = split_namespace(&self.0);

		if let Some(namespace) = namespace {
			out.push_str(namespace);
			out.push(':');
		}

		let mut first = true;

		for part in local.split(SEPARATORS) {
			if part == SKIP_MARKER {
				continue;
			}

			if !first {
				out.push('_');
			}

			out.push_str(part);
			first = false;
		}
	}

	/// Converts the author's spelling into a validated registry key.
	///
	/// # Errors
	///
	/// Returns an error if normalization produces an invalid key. This cannot
	/// happen for a value accepted by [`Self::parse`].
	pub fn normalize(&self) -> Result<NormalizedEntryIdentifier, IdentifierError> {
		NormalizedEntryIdentifier::parse(&self.normalized_str())
	}
}

fn check_part(part: &str, pos: usize, in_marks: bool) -> Result<bool, IdentifierError> {
	if part.is_empty() {
		return Err(IdentifierError::EmptyPart { pos });
	}

	if part == SKIP_MARKER {
		return if in_marks {
			Err(IdentifierError::MisplacedSkipMarker { pos })
		} else {
			Ok(false)
		};
	}

	part.find('!').map_or(Ok(true), |index| {
		Err(IdentifierError::MisplacedSkipMarker { pos: pos + index })
	})
}

fn validate_structure(local: &str, offset: usize) -> Result<(), IdentifierError> {
	let mut start = 0;
	let mut in_marks = false;
	let mut has_content = false;

	for (index, ch) in local.char_indices() {
		if !SEPARATORS.contains(&ch) {
			continue;
		}

		has_content |= check_part(&local[start..index], offset + start, in_marks)?;
		in_marks |= ch == '+';
		start = index + 1;
	}

	has_content |= check_part(&local[start..], offset + start, in_marks)?;

	if has_content {
		Ok(())
	} else {
		Err(IdentifierError::EmptyLocalPart)
	}
}

impl RegistryStrID {
	#[inline]
	#[must_use]
	pub fn as_str(&self) -> &str {
		&self.0
	}
}

impl AsRef<str> for RegistryStrID {
	#[inline]
	fn as_ref(&self) -> &str {
		&self.0
	}
}

impl std::borrow::Borrow<str> for RegistryStrID {
	#[inline]
	fn borrow(&self) -> &str {
		&self.0
	}
}

impl std::fmt::Display for RegistryStrID {
	fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		f.write_str(&self.0)
	}
}

impl std::str::FromStr for RegistryStrID {
	type Err = IdentifierError;

	fn from_str(value: &str) -> Result<Self, Self::Err> {
		Self::parse(value)
	}
}

impl TryFrom<&str> for RegistryStrID {
	type Error = IdentifierError;

	fn try_from(value: &str) -> Result<Self, Self::Error> {
		Self::parse(value)
	}
}

impl TryFrom<String> for RegistryStrID {
	type Error = IdentifierError;

	fn try_from(value: String) -> Result<Self, Self::Error> {
		Self::parse(&value)
	}
}

impl From<RegistryStrID> for String {
	fn from(value: RegistryStrID) -> Self {
		Self::from(&*value.0)
	}
}

impl serde::Serialize for RegistryStrID {
	fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
		serializer.serialize_newtype_struct("RegistryStrID", &*self.0)
	}
}

impl<'de> serde::Deserialize<'de> for RegistryStrID {
	fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
		#[derive(serde::Deserialize)]
		#[serde(rename = "RegistryStrID")]
		struct Raw(String);

		let Raw(value) = Raw::deserialize(deserializer)?;

		Self::parse(&value).map_err(serde::de::Error::custom)
	}
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod tests {
	use super::*;
	use proptest::prelude::*;

	fn normalized(raw: &str) -> String {
		RegistryStrID::parse(raw)
			.unwrap()
			.normalize()
			.unwrap()
			.to_string()
	}

	#[test]
	fn concept_examples_normalize_as_documented() {
		assert_eq!(normalized("rune-!-ansuz"), "rune_ansuz");
		assert_eq!(
			normalized("germanic:rune-elder_futhark-mannaz"),
			"germanic:rune_elder_futhark_mannaz"
		);
		assert_eq!(normalized("latin:c-lig-ae+acute"), "latin:c_lig_ae_acute");
		assert_eq!(normalized("c-let-a"), "c_let_a");
		assert_eq!(
			normalized("latin:s-let-a+breve+acute"),
			"latin:s_let_a_breve_acute"
		);
		assert_eq!(
			normalized("alchemical:n-sym-silver-2"),
			"alchemical:n_sym_silver_2"
		);
	}

	#[test]
	fn spelling_errors_are_reported_with_positions() {
		assert_eq!(RegistryStrID::parse(""), Err(IdentifierError::Empty));
		assert_eq!(
			RegistryStrID::parse("C-let-a"),
			Err(IdentifierError::InvalidChar { ch: 'C', pos: 0 })
		);
		assert_eq!(
			RegistryStrID::parse("a:b:c"),
			Err(IdentifierError::ExtraColon { pos: 3 })
		);
		assert_eq!(
			RegistryStrID::parse(":a"),
			Err(IdentifierError::EmptyNamespace)
		);
		assert_eq!(
			RegistryStrID::parse("a:"),
			Err(IdentifierError::EmptyLocalPart)
		);
		assert_eq!(
			RegistryStrID::parse("a b"),
			Err(IdentifierError::InvalidChar { ch: ' ', pos: 1 })
		);
		assert_eq!(
			RegistryStrID::parse("a-${b}"),
			Err(IdentifierError::InvalidChar { ch: '$', pos: 2 })
		);
	}

	#[test]
	fn part_structure_errors_are_reported() {
		assert_eq!(
			RegistryStrID::parse("a--b"),
			Err(IdentifierError::EmptyPart { pos: 2 })
		);
		assert_eq!(
			RegistryStrID::parse("-a"),
			Err(IdentifierError::EmptyPart { pos: 0 })
		);
		assert_eq!(
			RegistryStrID::parse("a-"),
			Err(IdentifierError::EmptyPart { pos: 2 })
		);
		assert_eq!(
			RegistryStrID::parse("a+"),
			Err(IdentifierError::EmptyPart { pos: 2 })
		);
		assert_eq!(
			RegistryStrID::parse("x:a--b"),
			Err(IdentifierError::EmptyPart { pos: 4 })
		);
	}

	#[test]
	fn the_skip_marker_must_be_a_whole_part_outside_marks() {
		assert_eq!(
			RegistryStrID::parse("a!b"),
			Err(IdentifierError::MisplacedSkipMarker { pos: 1 })
		);
		assert_eq!(
			RegistryStrID::parse("a-b!"),
			Err(IdentifierError::MisplacedSkipMarker { pos: 3 })
		);
		assert_eq!(
			RegistryStrID::parse("a+!"),
			Err(IdentifierError::MisplacedSkipMarker { pos: 2 })
		);
		assert_eq!(
			RegistryStrID::parse("!"),
			Err(IdentifierError::EmptyLocalPart)
		);
		assert_eq!(
			RegistryStrID::parse("x:!-!"),
			Err(IdentifierError::EmptyLocalPart)
		);
	}

	#[test]
	fn normalized_spelling_is_borrowed() {
		let raw = RegistryStrID::parse("latin:c_let_a").unwrap();

		assert!(raw.is_normalized());
		assert!(matches!(
			raw.normalized_str(),
			Cow::Borrowed("latin:c_let_a")
		));

		let raw = RegistryStrID::parse("latin:c-let-a").unwrap();

		assert!(!raw.is_normalized());
		assert!(matches!(raw.normalized_str(), Cow::Owned(_)));
	}

	#[test]
	fn raw_and_normalized_spellings_give_one_key() {
		let raw = RegistryStrID::parse("latin:c-let-a").unwrap();
		let written_normalized = RegistryStrID::parse("latin:c_let_a").unwrap();

		assert_eq!(raw.normalize(), written_normalized.normalize());
		assert_eq!(
			raw.normalize().unwrap(),
			NormalizedEntryIdentifier::parse("latin:c_let_a").unwrap()
		);
	}

	#[test]
	fn normalize_into_replaces_the_buffer_content() {
		let mut buffer = String::from("stale");

		RegistryStrID::parse("rune-!-ansuz")
			.unwrap()
			.normalize_into(&mut buffer);

		assert_eq!(buffer, "rune_ansuz");
	}

	#[test]
	fn ron_uses_the_newtype_form_of_the_concept() {
		let id: RegistryStrID = ron::de::from_str("RegistryStrID(\"rune-!-ansuz\")").unwrap();

		assert_eq!(id.as_str(), "rune-!-ansuz");
		// Without `struct_names` RON omits the name, and both spellings read back.
		let plain = ron::ser::to_string(&id).unwrap();

		assert_eq!(ron::de::from_str::<RegistryStrID>(&plain).unwrap(), id);

		let named =
			ron::ser::to_string_pretty(&id, ron::ser::PrettyConfig::new().struct_names(true)).unwrap();

		assert_eq!(named, "RegistryStrID(\"rune-!-ansuz\")");
		assert!(ron::de::from_str::<RegistryStrID>("RegistryStrID(\"Rune-Ansuz\")").is_err());
		assert!(ron::de::from_str::<RegistryStrID>("RegistryStrID(\"a--b\")").is_err());
	}

	#[derive(serde::Deserialize)]
	struct Holder {
		id: RegistryStrID,
	}

	#[test]
	fn the_identifier_works_as_a_field_of_an_entry() {
		let holder: Holder = ron::de::from_str("(id: RegistryStrID(\"c-lig-ae+acute\"))").unwrap();

		assert_eq!(holder.id.normalize().unwrap().as_str(), "c_lig_ae_acute");
	}

	/// A raw identifier built from known pieces, with the expected result.
	fn raw_identifier() -> impl Strategy<Value = (String, String)> {
		let part = "[a-z0-9_]{1,6}";
		let segment = prop_oneof![3 => part.prop_map(Some), 1 => Just(None)];

		(
			proptest::option::of("[a-z0-9_]{1,6}"),
			proptest::collection::vec(segment, 1..6),
			proptest::collection::vec("[a-z0-9_]{1,6}", 0..3),
		)
			.prop_filter("at least one part must remain", |(_, segments, marks)| {
				segments.iter().any(Option::is_some) || !marks.is_empty()
			})
			.prop_map(|(namespace, segments, marks)| {
				let mut raw = namespace
					.as_ref()
					.map_or_else(String::new, |namespace| format!("{namespace}:"));
				let mut expected = raw.clone();

				raw.push_str(
					&segments
						.iter()
						.map(|segment| segment.as_deref().unwrap_or("!"))
						.collect::<Vec<_>>()
						.join("-"),
				);

				let kept: Vec<&str> = segments
					.iter()
					.filter_map(Option::as_deref)
					.chain(marks.iter().map(String::as_str))
					.collect();

				expected.push_str(&kept.join("_"));

				for mark in &marks {
					raw.push('+');
					raw.push_str(mark);
				}

				(raw, expected)
			})
	}

	proptest! {
		#[test]
		fn normalization_matches_the_construction((raw, expected) in raw_identifier()) {
			let id = RegistryStrID::parse(&raw).unwrap();
			let key = id.normalize().unwrap();

			prop_assert_eq!(key.as_str(), expected.as_str());
		}

		#[test]
		fn the_result_is_always_a_valid_key((raw, _) in raw_identifier()) {
			let key = RegistryStrID::parse(&raw).unwrap().normalize().unwrap();

			prop_assert!(NormalizedEntryIdentifier::parse(key.as_str()).is_ok());
			prop_assert!(!key.as_str().contains(['-', '+', '!']));
		}

		#[test]
		fn normalization_is_idempotent((raw, _) in raw_identifier()) {
			let once = RegistryStrID::parse(&raw).unwrap().normalize().unwrap();
			let twice = RegistryStrID::parse(once.as_str()).unwrap().normalize().unwrap();

			prop_assert_eq!(once, twice);
		}

		#[test]
		fn normalize_into_agrees_with_normalize((raw, _) in raw_identifier(), stale in ".{0,8}") {
			let id = RegistryStrID::parse(&raw).unwrap();
			let mut buffer = stale;

			id.normalize_into(&mut buffer);

			let key = id.normalize().unwrap();

			prop_assert_eq!(buffer.as_str(), key.as_str());
		}

		#[test]
		fn is_normalized_means_no_allocation((raw, _) in raw_identifier()) {
			let id = RegistryStrID::parse(&raw).unwrap();

			prop_assert_eq!(id.is_normalized(), matches!(id.normalized_str(), Cow::Borrowed(_)));
		}

		#[test]
		fn parse_never_panics(value in ".*") {
			let _ = RegistryStrID::parse(&value);
		}
	}
}
