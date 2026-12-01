// SPDX-FileCopyrightText: © 2026 Yalla Nkardaz
// SPDX-License-Identifier: MPL-2.0

#[derive(Debug, Clone, Copy)]
pub struct EmbeddedLocale {
	pub lang_id: &'static str,
	pub sources: &'static [&'static str],
}

#[cfg(not(all(debug_assertions, not(target_arch = "wasm32"))))]
mod embedded {
	use super::EmbeddedLocale;

	include!(concat!(env!("OUT_DIR"), "/generated_locales.rs"));

	#[inline]
	pub fn all_locales() -> &'static [EmbeddedLocale] {
		EMBEDDED_LOCALES
	}
}

#[cfg(all(debug_assertions, not(target_arch = "wasm32")))]
mod dev_runtime {
	use std::collections::BTreeMap;
	use std::fs;
	use std::path::{Path, PathBuf};
	use std::sync::{Arc, OnceLock};

	use lampadion_hot_reload::{DirWatcher, FileFilter, HotCell};

	use super::EmbeddedLocale;

	static WATCHER: OnceLock<DirWatcher> = OnceLock::new();
	static CACHE: OnceLock<HotCell<Arc<[EmbeddedLocale]>, fn() -> Arc<[EmbeddedLocale]>>> = OnceLock::new();

	fn watcher() -> &'static DirWatcher {
		WATCHER.get_or_init(|| {
			let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("locales");
			DirWatcher::new(root, FileFilter::by_extensions(&["ftl"]))
		})
	}

	fn load_all_from_disk() -> Arc<[EmbeddedLocale]> {
		let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("locales");
		let mut map: BTreeMap<String, Vec<PathBuf>> = BTreeMap::new();

		if let Ok(entries) = fs::read_dir(&root) {
			for entry in entries.flatten() {
				let path = entry.path();
				let Some(name) = path.file_name().and_then(|n| n.to_str()) else {
					continue;
				};

				if path.is_file() && path.extension().is_some_and(|ext| ext == "ftl") {
					let lang_id = path.file_stem().unwrap().to_str().unwrap().to_string();
					map.entry(lang_id).or_default().push(path);
				} else if path.is_dir() {
					let lang_id = name.to_string();
					collect_paths(&path, map.entry(lang_id).or_default());
				}
			}
		}

		let mut result = Vec::with_capacity(map.len());
		for (lang_id, mut paths) in map {
			paths.sort();
			let mut sources = Vec::with_capacity(paths.len());
			for p in paths {
				let content = fs::read_to_string(&p).unwrap_or_else(|e| format!("# FTL READ ERROR in {}: {e}\n", p.display()));
				sources.push(&*Box::leak(content.into_boxed_str()));
			}
			result.push(EmbeddedLocale {
				lang_id: Box::leak(lang_id.into_boxed_str()),
				sources: Box::leak(sources.into_boxed_slice()),
			});
		}

		Arc::from(result)
	}

	fn collect_paths(dir: &Path, out: &mut Vec<PathBuf>) {
		let Ok(entries) = fs::read_dir(dir) else {
			return;
		};
		for entry in entries.flatten() {
			let path = entry.path();
			if path.is_dir() {
				collect_paths(&path, out);
			} else if path.extension().is_some_and(|ext| ext == "ftl") {
				out.push(path);
			}
		}
	}

	pub fn all_locales() -> Arc<[EmbeddedLocale]> {
		let w = watcher();
		let cell = CACHE.get_or_init(|| HotCell::new(load_all_from_disk));
		cell.get_cloned(w.revision())
	}

	pub fn current_revision() -> u64 {
		watcher().current_revision()
	}
}

#[cfg(all(debug_assertions, not(target_arch = "wasm32")))]
pub use dev_runtime::current_revision;

pub fn all_locales() -> impl AsRef<[EmbeddedLocale]> {
	#[cfg(not(all(debug_assertions, not(target_arch = "wasm32"))))]
	{
		embedded::all_locales()
	}
	#[cfg(all(debug_assertions, not(target_arch = "wasm32")))]
	{
		dev_runtime::all_locales()
	}
}
