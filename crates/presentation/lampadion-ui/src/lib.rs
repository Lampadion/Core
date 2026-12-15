// SPDX-FileCopyrightText: © 2026 Yalla Nkardaz
// SPDX-License-Identifier: MPL-2.0

#[cfg(any(feature = "desktop", feature = "propylaion"))]
pub mod desktop;

pub mod shared;

#[cfg(feature = "web")]
pub mod web;
