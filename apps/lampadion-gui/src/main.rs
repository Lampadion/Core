// SPDX-FileCopyrightText: © 2026 Yalla Nkardaz
// SPDX-License-Identifier: MPL-2.0

mod runtime;
mod shared;
mod windows;

use dioxus::prelude::*;
use runtime::context::AppContext;
use windows::WindowKind;

fn main() {
	let ctx = AppContext::init();
	let first = WindowKind::Main;

	LaunchBuilder::desktop()
		.with_cfg(first.config())
		.with_context(ctx)
		.launch(first.root());
}

// ПЕРЕВЕСТИ ПРИЛОЖЕНИЕ НА DIOXUS NATIVE + 0.8
