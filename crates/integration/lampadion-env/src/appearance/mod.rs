// SPDX-FileCopyrightText: © 2026 Yalla Nkardaz
// SPDX-License-Identifier: MPL-2.0

//! System appearance helpers built on `native_theme`.
//!
//! Re-exports live and fallback accessors for the active accent fill color,
//! contrast setting, and color scheme, along with hexadecimal color formatting.

/// Live and fallback accent color queries.
///
#[cfg(all(feature = "desktop", not(target_arch = "wasm32")))]
mod accent_color;
/// Color formatting utilities.
///
#[cfg(all(feature = "desktop", not(target_arch = "wasm32")))]
mod colors;
/// Live and fallback system contrast queries.
///
#[cfg(all(feature = "desktop", not(target_arch = "wasm32")))]
mod contrast;
/// Live and fallback color scheme queries.
mod theme_mode;

#[cfg(all(feature = "desktop", not(target_arch = "wasm32")))]
pub use accent_color::{system_accent_color, system_accent_color_or_default};

#[cfg(all(feature = "desktop", not(target_arch = "wasm32")))]
pub use colors::format_color_hex;

#[cfg(all(feature = "desktop", not(target_arch = "wasm32")))]
pub use contrast::{system_contrast, system_contrast_or_default};

pub use theme_mode::{system_scheme, system_scheme_or_default};
