// SPDX-FileCopyrightText: © 2026 Yalla Nkardaz
// SPDX-License-Identifier: MPL-2.0

use std::sync::Arc;

use dioxus::{logger::tracing, prelude::*};
use lampadion_model::application::gui::IconRef;

#[component]
pub fn Icon(icon: IconRef) -> Element {
	#[cfg(all(debug_assertions, not(target_arch = "wasm32")))]
	let _rev = {
		let mut rev = use_signal(lampadion_assets::current_revision);
		use_future(move || async move {
			loop {
				tokio::time::sleep(std::time::Duration::from_millis(150)).await;
				let latest = lampadion_assets::current_revision();
				if latest != *rev.peek() {
					rev.set(latest);
				}
			}
		});
		rev()
	};

	#[cfg(all(debug_assertions, target_arch = "wasm32", feature = "web"))]
	let _rev = {
		let mut rev = use_signal(|| 0u64);

		let icon_for_memo = icon.clone();
		let rel_path: Memo<Option<&'static str>> = use_memo(move || match &icon_for_memo {
			IconRef::Builtin(id) => {
				Some(Box::leak(format!("{}.svg", id.replace('.', "/")).into_boxed_str()) as &'static str)
			}
			IconRef::Extension { .. } => None,
		});

		use_future(move || async move {
			let Some(path) = *rel_path.read() else { return };
			loop {
				gloo_timers::future::TimeoutFuture::new(300).await;
				if lampadion_assets::refresh_svg(path).await {
					rev += 1;
				}
			}
		});
		rev()
	};

	match icon {
		IconRef::Builtin(id) => match lampadion_assets::builtin_svg(&id) {
			Some(svg) => rsx! {
				span { style: "display: contents;", dangerous_inner_html: svg }
			},
			None => {
				tracing::warn!("unknown builtin icon: {id}");
				rsx! {
					span { class: "icon-missing" }
				}
			}
		},
		IconRef::Extension { ext, path } => rsx! {
			ExtensionIcon { ext, path }
		},
	}
}

#[component]
fn ExtensionIcon(ext: Arc<str>, path: Arc<str>) -> Element {
	rsx! {
		img { class: "icon", src: "lampadion-ext://{ext}/{path}" }
	}
}
