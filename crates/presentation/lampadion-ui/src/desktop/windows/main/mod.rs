// SPDX-FileCopyrightText: © 2026 Yalla Nkardaz
// SPDX-License-Identifier: MPL-2.0

mod actions;
mod components;
mod layout;
mod state;
mod tabs_builtin;
mod views;
mod window;

pub use actions::MainWindowActions;
pub use layout::DesktopApplicationLayout;
pub use window::use_window_context;

#[cfg(feature = "web")]
pub mod preview;

#[cfg(feature = "web")]
pub use preview::DesktopApplicationPreview;
