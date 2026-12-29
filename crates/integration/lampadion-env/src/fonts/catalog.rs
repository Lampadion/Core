// SPDX-FileCopyrightText: © 2026 Yalla Nkardaz
// SPDX-License-Identifier: MPL-2.0

use fontdb::Database;

use super::availability::{
	FontAvailability, FontLookupError, SystemFontCatalog, font_availability_in_catalog,
};

/// System font catalog backed by [`fontdb::Database`].
#[derive(Debug)]
pub struct FontdbCatalog {
	database: Database,
}

impl FontdbCatalog {
	/// Loads system fonts for the current target platform into a new catalog.
	pub fn load_system() -> Self {
		let mut database = Database::new();
		database.load_system_fonts();
		Self { database }
	}

	/// Checks whether `family_name` is installed in this loaded catalog.
	///
	/// # Errors
	///
	/// Returns [`FontLookupError::EmptyName`] if `family_name` is blank, or
	/// [`FontLookupError::CatalogUnavailable`] if the catalog query fails.
	pub fn availability(&self, family_name: &str) -> Result<FontAvailability, FontLookupError> {
		font_availability_in_catalog(self, family_name)
	}
}

impl SystemFontCatalog for FontdbCatalog {
	fn contains_family(&self, family_name: &str) -> Result<bool, FontLookupError> {
		let exists = self.database.faces().any(|face| {
			face
				.families
				.iter()
				.any(|(name, _)| name.eq_ignore_ascii_case(family_name))
		});
		Ok(exists)
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn prints_missing_status_for_nonexistent_system_font() {
		let catalog = FontdbCatalog::load_system();
		let font_name = "Lampadion Phantom Serif";
		let status = catalog
			.availability(font_name)
			.expect("system font catalog query should succeed");
		println!("FontdbCatalog::availability({font_name:?}): {status:?}");
		assert_eq!(status, FontAvailability::Missing);
	}

	#[test]
	fn print_noto_sans_existence_status() {
		let catalog = FontdbCatalog::load_system();
		let font_name = "Noto Sans";
		let status = catalog
			.availability(font_name)
			.expect("system font catalog query should succeed");
		println!("FontdbCatalog::availability({font_name:?}): {status:?}");
	}
}
