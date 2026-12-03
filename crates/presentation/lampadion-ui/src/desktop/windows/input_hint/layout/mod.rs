// SPDX-FileCopyrightText: © 2026 Yalla Nkardaz
// SPDX-License-Identifier: MPL-2.0

use dioxus::prelude::*;
use dioxus_html_macro::html;

#[component]
pub fn DekstopInputHintLayout() -> Element {
	html! {
		<div class="window-container">
			<main class="main-content">"Подсказка ввода"</main>
		</div>
	}
}
