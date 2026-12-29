// SPDX-FileCopyrightText: © 2026 Yalla Nkardaz
// SPDX-License-Identifier: MPL-2.0

mod availability;
#[cfg(all(feature = "desktop", not(target_arch = "wasm32")))]
mod catalog;

#[cfg(all(feature = "desktop", not(target_arch = "wasm32")))]
pub use catalog::FontdbCatalog;
