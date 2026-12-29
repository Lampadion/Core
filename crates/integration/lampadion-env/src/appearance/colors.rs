// SPDX-FileCopyrightText: © 2026 Yalla Nkardaz
// SPDX-License-Identifier: MPL-2.0

use native_theme::Color;

/// Formats `color` as `#RRGGBB` or `#RRGGBBAA` using its 8-bit sRGB channels.
///
/// Opaque colors (`alpha == 255`) are formatted without the alpha channel.
pub fn format_color_hex(color: Color) -> String {
	let [red, green, blue, alpha] = color.to_srgb8();
	if alpha == u8::MAX {
		return format!("#{red:02X}{green:02X}{blue:02X}");
	}
	format!("#{red:02X}{green:02X}{blue:02X}{alpha:02X}")
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn opaque_color_formats_without_alpha() {
		let color = Color {
			r: 1.0,
			g: 0.0,
			b: 0.0,
			a: 1.0,
		};
		assert_eq!(format_color_hex(color), "#FF0000");
	}

	#[test]
	fn semi_transparent_color_formats_with_alpha() {
		let color = Color {
			r: 0.0,
			g: 0.0,
			b: 0.0,
			a: 0.5,
		};
		assert_eq!(format_color_hex(color), "#00000080");
	}
}
