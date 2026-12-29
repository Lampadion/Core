// SPDX-FileCopyrightText: © 2026 Yalla Nkardaz
// SPDX-License-Identifier: MPL-2.0

use std::fmt;

/// Result of checking whether a named font family is installed in the OS.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum FontAvailability {
	Installed,
	Missing,
}

/// Errors returned while querying system font availability.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FontLookupError {
	EmptyName,
	CatalogUnavailable(String),
}

impl fmt::Display for FontLookupError {
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		match self {
			Self::EmptyName => f.write_str("font family name must not be empty"),
			Self::CatalogUnavailable(reason) => {
				write!(f, "system font catalog unavailable: {reason}")
			}
		}
	}
}

impl std::error::Error for FontLookupError {}

/// Abstraction over a system font catalog used to check family availability.
pub trait SystemFontCatalog {
	/// Returns `true` if `family_name` (already trimmed and non-empty) exists.
	///
	/// # Errors
	///
	/// Returns [`FontLookupError::CatalogUnavailable`] if querying the OS
	/// font provider fails.
	fn contains_family(&self, family_name: &str) -> Result<bool, FontLookupError>;
}

/// Checks whether a font family is available in the provided system catalog.
///
/// # Errors
///
/// Returns [`FontLookupError::EmptyName`] if `family_name` is blank, or
/// [`FontLookupError::CatalogUnavailable`] if the catalog query fails.
pub fn font_availability_in_catalog<C: SystemFontCatalog + ?Sized>(
	catalog: &C,
	family_name: &str,
) -> Result<FontAvailability, FontLookupError> {
	let normalized_name = family_name.trim();
	if normalized_name.is_empty() {
		return Err(FontLookupError::EmptyName);
	}

	if catalog.contains_family(normalized_name)? {
		return Ok(FontAvailability::Installed);
	}

	Ok(FontAvailability::Missing)
}

#[cfg(test)]
mod tests {
	use super::*;

	struct StubCatalog {
		families: Vec<&'static str>,
		fail_query: bool,
	}

	impl SystemFontCatalog for StubCatalog {
		fn contains_family(&self, family_name: &str) -> Result<bool, FontLookupError> {
			if self.fail_query {
				return Err(FontLookupError::CatalogUnavailable("stub failure".into()));
			}

			Ok(
				self
					.families
					.iter()
					.any(|candidate| candidate.eq_ignore_ascii_case(family_name)),
			)
		}
	}

	#[test]
	fn rejects_empty_or_whitespace_font_name() {
		let catalog = StubCatalog {
			families: vec!["Noto Sans"],
			fail_query: false,
		};

		let err = font_availability_in_catalog(&catalog, "   ").unwrap_err();
		assert_eq!(err, FontLookupError::EmptyName);
	}

	#[test]
	fn reports_installed_when_family_matches() {
		let catalog = StubCatalog {
			families: vec!["Noto Sans"],
			fail_query: false,
		};

		let status = font_availability_in_catalog(&catalog, "  noto sans  ")
			.expect("valid catalog query should succeed");
		assert_eq!(status, FontAvailability::Installed);
	}

	#[test]
	fn reports_missing_when_family_is_absent() {
		let catalog = StubCatalog {
			families: vec!["Noto Sans"],
			fail_query: false,
		};

		let status =
			font_availability_in_catalog(&catalog, "Quivira").expect("valid catalog query should succeed");
		assert_eq!(status, FontAvailability::Missing);
	}

	#[test]
	fn prints_missing_status_for_nonexistent_font() {
		let catalog = StubCatalog {
			families: vec!["Noto Sans", "DejaVu Sans"],
			fail_query: false,
		};
		let font_name = "Lampadion Phantom Serif";

		let status =
			font_availability_in_catalog(&catalog, font_name).expect("valid catalog query should succeed");
		println!("font_availability_in_catalog({font_name:?}): {status:?}");
		assert_eq!(status, FontAvailability::Missing);
	}

	#[test]
	fn propagates_catalog_error() {
		let catalog = StubCatalog {
			families: Vec::new(),
			fail_query: true,
		};

		let err = font_availability_in_catalog(&catalog, "Noto Sans").unwrap_err();
		assert!(matches!(err, FontLookupError::CatalogUnavailable(_)));
	}
}
