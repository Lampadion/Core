// SPDX-FileCopyrightText: © 2026 Yalla Nkardaz
// SPDX-License-Identifier: MPL-2.0

use native_theme::{Error, Scheme, Theme};

/// Reads the live OS theme and returns its active [`Scheme`].
///
/// # Errors
///
/// Returns [`Error`] if reading the system theme fails.
pub fn system_scheme() -> Result<Scheme, Error> {
	Ok(Theme::from_system()?.context().scheme)
}

/// Reads the live OS theme's [`Scheme`], falling back to the platform preset
/// when the OS theme cannot be read.
pub fn system_scheme_or_default() -> Scheme {
	Theme::from_system_or_default().context().scheme
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn fallback_matches_default_context_scheme() {
		let expected = Theme::from_system_or_default().context().scheme;
		assert_eq!(system_scheme_or_default(), expected);
	}

	#[test]
	fn prints_active_system_scheme() {
		match system_scheme() {
			Ok(scheme) => println!("system_scheme(): {scheme:?}"),
			Err(err) => {
				println!("system_scheme() failed: {err}; using fallback");
				let fallback = system_scheme_or_default();
				println!("system_scheme_or_default(): {fallback:?}");
			}
		}
	}
}
