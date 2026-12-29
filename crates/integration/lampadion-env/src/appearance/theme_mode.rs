// SPDX-FileCopyrightText: © 2026 Yalla Nkardaz
// SPDX-License-Identifier: MPL-2.0

#[cfg(all(not(target_arch = "wasm32"), feature = "desktop"))]
use native_theme::{Scheme, Theme};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ThemeScheme {
	Light,
	Dark,
}

#[derive(Debug)]
pub enum ThemeSchemeError {
	#[cfg(all(not(target_arch = "wasm32"), feature = "desktop"))]
	Desktop(native_theme::Error),
	#[cfg(all(target_arch = "wasm32", feature = "web"))]
	WebUnavailable,
	#[cfg(all(target_arch = "wasm32", feature = "web"))]
	MatchMediaFailed,
	#[cfg(all(target_arch = "wasm32", feature = "web"))]
	QueryEvaluationFailed,
	UnsupportedPlatform,
}

/// Reads the live system or browser theme and returns its active [`ThemeScheme`].
///
/// # Errors
///
/// Returns [`ThemeSchemeError`] if reading the active scheme fails or no
/// supported backend feature is enabled for the current platform.
pub fn system_scheme() -> Result<ThemeScheme, ThemeSchemeError> {
	#[cfg(all(target_arch = "wasm32", feature = "web"))]
	{
		let window = web_sys::window().ok_or(ThemeSchemeError::WebUnavailable)?;
		let media_query = window
			.match_media("(prefers-color-scheme: dark)")
			.map_err(|_| ThemeSchemeError::MatchMediaFailed)?
			.ok_or(ThemeSchemeError::QueryEvaluationFailed)?;

		Ok(match media_query.matches() {
			true => ThemeScheme::Dark,
			false => ThemeScheme::Light,
		})
	}

	#[cfg(all(not(target_arch = "wasm32"), feature = "desktop"))]
	{
		let scheme = Theme::from_system()
			.map_err(ThemeSchemeError::Desktop)?
			.context()
			.scheme;
		Ok(match scheme {
			Scheme::Light => ThemeScheme::Light,
			Scheme::Dark => ThemeScheme::Dark,
		})
	}

	#[cfg(not(any(
		all(target_arch = "wasm32", feature = "web"),
		all(not(target_arch = "wasm32"), feature = "desktop"),
	)))]
	{
		Err(ThemeSchemeError::UnsupportedPlatform)
	}
}

/// Reads the live system or browser [`ThemeScheme`], falling back to
/// [`ThemeScheme::Light`] when reading fails or no backend is active.
pub fn system_scheme_or_default() -> ThemeScheme {
	#[cfg(all(target_arch = "wasm32", feature = "web"))]
	{
		match system_scheme() {
			Ok(scheme) => scheme,
			Err(_) => ThemeScheme::Light,
		}
	}

	#[cfg(all(not(target_arch = "wasm32"), feature = "desktop"))]
	{
		let scheme = Theme::from_system_or_default().context().scheme;
		match scheme {
			Scheme::Light => ThemeScheme::Light,
			Scheme::Dark => ThemeScheme::Dark,
		}
	}

	#[cfg(not(any(
		all(target_arch = "wasm32", feature = "web"),
		all(not(target_arch = "wasm32"), feature = "desktop"),
	)))]
	{
		ThemeScheme::Light
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	#[cfg(all(not(target_arch = "wasm32"), feature = "desktop"))]
	#[test]
	fn fallback_matches_default_context_scheme() {
		let expected = match Theme::from_system_or_default().context().scheme {
			Scheme::Light => ThemeScheme::Light,
			Scheme::Dark => ThemeScheme::Dark,
		};
		assert_eq!(system_scheme_or_default(), expected);
	}

	#[cfg(all(target_arch = "wasm32", feature = "web"))]
	#[test]
	fn fallback_is_light_outside_browser() {
		assert_eq!(system_scheme_or_default(), ThemeScheme::Light);
	}

	#[cfg(not(any(
		all(target_arch = "wasm32", feature = "web"),
		all(not(target_arch = "wasm32"), feature = "desktop"),
	)))]
	#[test]
	fn unsupported_platform_returns_error_and_light_fallback() {
		assert!(matches!(
			system_scheme(),
			Err(ThemeSchemeError::UnsupportedPlatform)
		));
		assert_eq!(system_scheme_or_default(), ThemeScheme::Light);
	}

	#[test]
	fn prints_active_system_scheme() {
		match system_scheme() {
			Ok(scheme) => println!("system_scheme(): {scheme:?}"),
			Err(err) => {
				println!("system_scheme() failed: {err:?}; using fallback");
				let fallback = system_scheme_or_default();
				println!("system_scheme_or_default(): {fallback:?}");
			}
		}
	}
}
