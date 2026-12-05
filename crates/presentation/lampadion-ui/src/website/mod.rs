// SPDX-FileCopyrightText: © 2026 Yalla Nkardaz
// SPDX-License-Identifier: MPL-2.0

mod components;
mod hooks;
mod layout;

use crate::website::layout::WebsiteLayout;
use dioxus::prelude::*;

use crate::shared::ScopedStyle;

use lampadion_assets::FAVICON;
use lampadion_styles::shared::UI_RESET;
use lampadion_styles::website::UI_WEBSITE_MAIN;

#[component]
pub fn App() -> Element {
	#[cfg(all(debug_assertions, target_arch = "wasm32", feature = "website"))]
	use_future(move || async move {
		loop {
			let _ = lampadion_l10n::poll_updates().await;
			gloo_timers::future::TimeoutFuture::new(1000).await;
		}
	});

	rsx! {
		document::Link { rel: "icon", href: FAVICON, r#type: "image/svg+xml" }
		ScopedStyle { sheet: &UI_RESET }
		ScopedStyle { sheet: &UI_WEBSITE_MAIN }

		WebsiteLayout {}
	}
}
