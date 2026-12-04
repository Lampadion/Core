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

	#[cfg(all(debug_assertions, target_arch = "wasm32", feature = "website"))]
	let _rev = {
		let mut rev = use_signal(|| 0u64);
		let id_for_poll = match &icon {
			IconRef::Builtin(id) => Some(id.clone()),
			IconRef::Extension { .. } => None,
		};

		use_future(move || {
			let id = id_for_poll.clone();
			async move {
				let Some(id) = id else { return };
				// Преобразуем ID вида "ui.controls.minimize" в относительный путь "ui/controls/minimize.svg"
				let rel_path: &'static str = Box::leak(format!("{}.svg", id.replace('.', "/")).into_boxed_str());

				loop {
					gloo_timers::future::TimeoutFuture::new(300).await;
					if lampadion_assets::refresh_svg(rel_path).await {
						rev += 1;
					}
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
