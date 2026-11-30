// SPDX-FileCopyrightText: © 2026 Yalla Nkardaz
// SPDX-License-Identifier: MPL-2.0

use dioxus::prelude::*;
use dioxus_html_macro::html;

use crate::desktop::shared::components::common::Titlebar;
use crate::desktop::windows::main::components::navigation::Sidebar;
use crate::desktop::windows::main::views::HomeView;

#[component]
pub fn DesktopApplicationLayout() -> Element {
	html! {
		<div class="window-container">
			<Titlebar />
			<main class="main-content">
				<div class="main-content__left-island">
					<Sidebar />
				</div>
				<div class="main-content__right-island">
					<HomeView />
				</div>
			</main>
		</div>
	}
}
