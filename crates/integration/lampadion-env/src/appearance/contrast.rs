// SPDX-FileCopyrightText: © 2026 Yalla Nkardaz
// SPDX-License-Identifier: MPL-2.0

use native_theme::{Contrast, Error, Theme};

/// Reads the live OS theme and returns its active [`Contrast`] setting.
///
/// # Errors
///
/// Returns [`Error`] if reading the system theme fails.
pub fn system_contrast() -> Result<Contrast, Error> {
	Ok(Theme::from_system()?.context().contrast)
}

/// Reads the live OS theme's [`Contrast`] setting, falling back to the
/// platform preset when the OS theme cannot be read.
pub fn system_contrast_or_default() -> Contrast {
	Theme::from_system_or_default().context().contrast
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn fallback_matches_default_context_contrast() {
		let expected = Theme::from_system_or_default().context().contrast;
		assert_eq!(system_contrast_or_default(), expected);
	}

	#[test]
	fn prints_active_system_contrast() {
		match system_contrast() {
			Ok(contrast) => println!("system_contrast(): {contrast:?}"),
			Err(err) => {
				println!("system_contrast() failed: {err}; using fallback");
				let fallback = system_contrast_or_default();
				println!("system_contrast_or_default(): {fallback:?}");
			}
		}
	}
}
