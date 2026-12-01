// SPDX-FileCopyrightText: © 2026 Yalla Nkardaz
// SPDX-License-Identifier: MPL-2.0

mod components;
mod hooks;
mod layout;

use crate::website::layout::WebsiteLayout;
use dioxus::prelude::*;

use crate::shared::ScopedStyle;

use lampadion_assets::icons::FAVICON;
use lampadion_styles::shared::UI_RESET;
use lampadion_styles::website::UI_WEBSITE_MAIN;

#[component]
pub fn App() -> Element {
	rsx! {
					document::Link { rel: "icon", href: FAVICON, r#type: "image/svg+xml" }
					ScopedStyle { sheet: &UI_RESET }
					ScopedStyle { sheet: &UI_WEBSITE_MAIN }

					WebsiteLayout {}

	}
}
