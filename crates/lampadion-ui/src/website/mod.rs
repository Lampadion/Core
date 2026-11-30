// SPDX-FileCopyrightText: © 2026 Yalla Nkardaz
// SPDX-License-Identifier: MPL-2.0

mod components;
mod hooks;
mod layout;

use crate::website::layout::WebsiteLayout;
use dioxus::prelude::*;

use lampadion_assets::icons::FAVICON;
use lampadion_assets::styles::{RESET, WEBSITE_MAIN};

#[component]
pub fn App() -> Element {
	rsx! {
		document::Link { rel: "icon", href: FAVICON, r#type: "image/svg+xml" }
		document::Stylesheet { href: RESET }
		document::Stylesheet { href: WEBSITE_MAIN }

		WebsiteLayout {}

	}
}
