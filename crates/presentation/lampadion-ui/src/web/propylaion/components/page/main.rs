// SPDX-FileCopyrightText: © 2026 Yalla Nkardaz
// SPDX-License-Identifier: MPL-2.0

use dioxus::prelude::*;
use dioxus_html_macro::html;

use crate::desktop::windows::main::DesktopApplicationPreview;

#[component]
pub fn Main() -> Element {
	html! {
		<main>
			<DesktopApplicationPreview />
		</main>
	}
}
