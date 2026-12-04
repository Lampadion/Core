// SPDX-FileCopyrightText: © 2026 Yalla Nkardaz
// SPDX-License-Identifier: MPL-2.0

use dioxus::prelude::*;
use lampadion_model::application::gui::TabId;

use crate::desktop::tabs::TabRegistry;
use crate::desktop::windows::main::tabs_builtin::register_builtin_tabs;

const DEFAULT_TAB: &str = "main:home";

pub fn use_window_context() {
	use_context_provider(|| {
		let mut reg = TabRegistry::new();
		register_builtin_tabs(&mut reg);
		reg
	});

	use_context_provider(|| Signal::new(TabId::new(DEFAULT_TAB).unwrap()));
}
