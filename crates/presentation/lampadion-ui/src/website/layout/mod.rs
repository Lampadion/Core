// SPDX-FileCopyrightText: © 2026 Yalla Nkardaz
// SPDX-License-Identifier: MPL-2.0

use dioxus::prelude::*;

use crate::website::components::page::{Footer, Header, Main};

#[component]
pub fn WebsiteLayout() -> Element {
	rsx! {
		Header {}
		Main {}
		Footer {}
	}
}
