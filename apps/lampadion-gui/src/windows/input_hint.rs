// SPDX-FileCopyrightText: © 2026 Yalla Nkardaz
// SPDX-License-Identifier: MPL-2.0

use crate::windows::common::{base_config, frameless};
use lampadion_styles::desktop::WINDOW_INPUT_HINT;
use lampadion_styles::shared::RESET;
use lampadion_ui::desktop::windows::input_hint::DekstopInputHintLayout;
use lampadion_ui::shared::ScopedStyle;

use dioxus::desktop::{Config, LogicalSize, use_window};
use dioxus::prelude::*;

pub fn config() -> Config {
	let size = LogicalSize::new(400.0, 200.0);
	base_config(
		"desktop-application__input-hint-window-root",
		"Lampadion Input Hint Window",
		frameless("Lampadion — Input hint", size).with_min_inner_size(size),
	)
}

#[component]
pub fn Root() -> Element {
	rsx! {
		ScopedStyle { sheet: &RESET }
		ScopedStyle { sheet: &WINDOW_INPUT_HINT }
		DekstopInputHintLayout {}
	}
}
