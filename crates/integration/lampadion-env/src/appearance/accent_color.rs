// SPDX-FileCopyrightText: © 2026 Yalla Nkardaz
// SPDX-License-Identifier: MPL-2.0

use native_theme::{Color, Error, Theme};

/// Reads the live OS theme and returns its resolved accent fill color.
///
/// # Errors
///
/// Returns [`Error`] if reading the system theme fails.
pub fn system_accent_color() -> Result<Color, Error> {
	Ok(Theme::from_system()?.resolve_current().colors.accent.fill)
}

/// Reads the live OS theme's accent fill color, falling back to the platform
/// preset when the OS theme cannot be read.
pub fn system_accent_color_or_default() -> Color {
	Theme::from_system_or_default()
		.resolve_current()
		.colors
		.accent
		.fill
}

#[cfg(test)]
use super::format_color_hex;

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn fallback_returns_opaque_accent_color() {
		let color = system_accent_color_or_default();
		let [_, _, _, alpha] = color.to_srgb8();
		assert_eq!(alpha, u8::MAX);
	}

	#[test]
	fn prints_active_system_accent_color() {
		match system_accent_color() {
			Ok(color) => {
				let hex = format_color_hex(color);
				println!("system_accent_color(): {color:?} ({hex})");
			}
			Err(err) => {
				println!("system_accent_color() failed: {err}; using fallback");
				let fallback = system_accent_color_or_default();
				let fallback_hex = format_color_hex(fallback);
				println!("system_accent_color_or_default(): {fallback:?} ({fallback_hex})");
			}
		}
	}
}
