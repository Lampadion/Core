// SPDX-FileCopyrightText: © 2026 Yalla Nkardaz
// SPDX-License-Identifier: MPL-2.0

use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, Ordering};

use dioxus::prelude::*;

use lampadion_styles::StyleSheet;

static NEXT_INSTANCE_ID: AtomicU64 = AtomicU64::new(1);

#[derive(Default)]
struct StyleEntry {
	owner_id: u64,
	active_ids: Vec<u64>,
}

static STYLE_REGISTRY: GlobalSignal<HashMap<usize, StyleEntry>> = Signal::global(HashMap::new);

#[component]
pub fn ScopedStyle(sheet: &'static StyleSheet) -> Element {
	#[cfg(all(debug_assertions, not(target_arch = "wasm32")))]
	let _rev = {
		let mut rev = use_signal(lampadion_styles::current_revision);
		use_future(move || async move {
			loop {
				tokio::time::sleep(std::time::Duration::from_millis(150)).await;
				let latest = lampadion_styles::current_revision();
				if latest != *rev.peek() {
					rev.set(latest);
				}
			}
		});
		rev()
	};

	let sheet_ptr = std::ptr::from_ref(sheet) as usize;
	let instance_id = use_hook(|| NEXT_INSTANCE_ID.fetch_add(1, Ordering::Relaxed));

	use_hook(|| {
		let mut map = STYLE_REGISTRY.write();
		let entry = map.entry(sheet_ptr).or_insert_with(|| StyleEntry {
			owner_id: instance_id,
			active_ids: Vec::new(),
		});
		entry.active_ids.push(instance_id);
	});

	use_drop(move || {
		let mut map = STYLE_REGISTRY.write();
		if let Some(entry) = map.get_mut(&sheet_ptr) {
			entry.active_ids.retain(|&id| id != instance_id);

			if entry.active_ids.is_empty() {
				map.remove(&sheet_ptr);
			} else if entry.owner_id == instance_id {
				entry.owner_id = entry.active_ids[0];
			}
		}
	});

	let is_owner = STYLE_REGISTRY
		.read()
		.get(&sheet_ptr)
		.is_some_and(|entry| entry.owner_id == instance_id);

	#[cfg(all(debug_assertions, target_arch = "wasm32", feature = "website"))]
	let mut live_css = use_signal(|| Option::<String>::None);

	#[cfg(all(debug_assertions, target_arch = "wasm32", feature = "website"))]
	use_future(move || async move {
		let url = sheet.dev_url();
		loop {
			gloo_timers::future::TimeoutFuture::new(300).await;

			let am_i_owner = STYLE_REGISTRY
				.read()
				.get(&sheet_ptr)
				.is_some_and(|entry| entry.owner_id == instance_id);

			if !am_i_owner {
				continue;
			}

			if let Ok(resp) = gloo_net::http::Request::get(url).send().await
				&& resp.ok()
				&& let Ok(text) = resp.text().await
				&& live_css.peek().as_deref() != Some(text.as_str())
			{
				live_css.set(Some(text));
			}
		}
	});

	if !is_owner {
		return rsx! {};
	}

	#[cfg(all(debug_assertions, target_arch = "wasm32", feature = "website"))]
	if let Some(ref css) = *live_css.read() {
		return rsx! {
			style { "{css}" }
		};
	}

	let css = sheet.as_str();
	rsx! {
		style { {css} }
	}
}
