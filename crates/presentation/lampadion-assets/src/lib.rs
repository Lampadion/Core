// SPDX-FileCopyrightText: © 2026 Yalla Nkardaz
// SPDX-License-Identifier: MPL-2.0

use dioxus::prelude::*;

pub const FAVICON: Asset = asset!("/assets/graphics/icons/application/logo.svg");

include!(concat!(env!("OUT_DIR"), "/generated_icons.rs"));

#[cfg(not(debug_assertions))]
#[inline]
pub(crate) fn resolve_svg(_rel_path: &'static str, embedded: &'static str) -> &'static str {
	embedded
}

#[cfg(all(debug_assertions, not(target_arch = "wasm32")))]
mod dev_runtime {
	use std::collections::HashMap;
	use std::fs;
	use std::path::Path;
	use std::sync::{OnceLock, RwLock};

	use lampadion_hot_reload::{DirWatcher, FileFilter};

	static WATCHER: OnceLock<DirWatcher> = OnceLock::new();
	static CACHE: OnceLock<RwLock<(u64, HashMap<&'static str, &'static str>)>> = OnceLock::new();

	fn watcher() -> &'static DirWatcher {
		WATCHER.get_or_init(|| {
			let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/graphics/icons");
			DirWatcher::new(root, FileFilter::by_extensions(&["svg"]))
		})
	}

	pub fn resolve_svg(rel_path: &'static str, embedded: &'static str) -> &'static str {
		let rev = watcher().current_revision();
		let cache = CACHE.get_or_init(|| RwLock::new((0, HashMap::new())));

		if let Ok(guard) = cache.read()
			&& guard.0 == rev
			&& let Some(&cached) = guard.1.get(rel_path)
		{
			return cached;
		}

		let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/graphics/icons");
		let full = root.join(rel_path);
		let svg = fs::read_to_string(&full)
			.map(|raw| &*Box::leak(raw.into_boxed_str()))
			.unwrap_or(embedded);

		if let Ok(mut guard) = cache.write() {
			if guard.0 != rev {
				guard.0 = rev;
				guard.1.clear();
			}
			guard.1.insert(rel_path, svg);
		}

		svg
	}

	pub fn current_revision() -> u64 {
		watcher().current_revision()
	}
}

#[cfg(all(debug_assertions, not(target_arch = "wasm32")))]
pub(crate) use dev_runtime::resolve_svg;

#[cfg(all(debug_assertions, not(target_arch = "wasm32")))]
pub use dev_runtime::current_revision;

#[cfg(all(debug_assertions, target_arch = "wasm32"))]
mod web_dev_runtime {
	use lampadion_hot_reload::WebAssetStore;

	static SVGS: WebAssetStore = WebAssetStore::new("http://127.0.0.1:41730/dev-icons");

	pub fn resolve_svg(rel_path: &'static str, embedded: &'static str) -> &'static str {
		SVGS.get(rel_path, embedded)
	}

	pub async fn refresh_svg(rel_path: &'static str) -> bool {
		SVGS.refresh(rel_path).await
	}

	pub fn current_revision() -> u64 {
		SVGS.current_revision()
	}
}

#[cfg(all(debug_assertions, target_arch = "wasm32"))]
pub(crate) use web_dev_runtime::resolve_svg;

#[cfg(all(debug_assertions, target_arch = "wasm32"))]
pub use web_dev_runtime::{current_revision, refresh_svg};
