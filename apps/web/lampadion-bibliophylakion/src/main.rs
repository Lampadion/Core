// SPDX-FileCopyrightText: © 2026 Yalla Nkardaz
// SPDX-License-Identifier: MPL-2.0

use dioxus::prelude::LaunchBuilder;
use lampadion_ui::web::bibliophylakion::App;

fn main() {
	// dioxus::logger::init(dioxus::logger::tracing::Level::INFO).expect("logger");

	LaunchBuilder::new()
		.with_cfg(dioxus::web::Config::new().rootname("website-root"))
		.launch(App);
}
