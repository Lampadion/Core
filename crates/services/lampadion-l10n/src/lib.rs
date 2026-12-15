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
	static CACHE: OnceLock<HotCell<Arc<[EmbeddedLocale]>, fn() -> Arc<[EmbeddedLocale]>>> =
		OnceLock::new();

	fn watcher() -> &'static DirWatcher {
		WATCHER.get_or_init(|| {
			let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("locale");
			DirWatcher::new(root, FileFilter::by_extensions(&["ftl"]))
		})
	}

	fn load_all_from_disk() -> Arc<[EmbeddedLocale]> {
		let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("locale");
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
				let content = fs::read_to_string(&p)
					.unwrap_or_else(|e| format!("# FTL READ ERROR in {}: {e}\n", p.display()));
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

#[cfg(all(debug_assertions, target_arch = "wasm32"))]
mod web_dev_runtime {
	use std::collections::BTreeMap;
	use std::sync::{OnceLock, RwLock};

	use lampadion_hot_reload::Revision;

	use super::{EmbeddedLocale, embedded};

	const DEV_LOCALES_BASE: &str = "http://127.0.0.1:41730/dev-locales";

	static REVISION: OnceLock<Revision> = OnceLock::new();
	static LIVE_LOCALES: OnceLock<RwLock<Option<&'static [EmbeddedLocale]>>> = OnceLock::new();
	static LAST_SNAPSHOT: OnceLock<RwLock<String>> = OnceLock::new();

	fn revision() -> &'static Revision {
		REVISION.get_or_init(Revision::new)
	}

	fn store() -> &'static RwLock<Option<&'static [EmbeddedLocale]>> {
		LIVE_LOCALES.get_or_init(|| RwLock::new(None))
	}

	pub fn all_locales() -> &'static [EmbeddedLocale] {
		if let Some(live) = *store().read().unwrap() {
			live
		} else {
			embedded::all_locales()
		}
	}

	pub fn current_revision() -> u64 {
		revision().current()
	}

	pub async fn poll_updates() -> bool {
		let index_url = format!("{DEV_LOCALES_BASE}/index.tsv");
		let Ok(resp) = gloo_net::http::Request::get(&index_url).send().await else {
			return false;
		};
		if !resp.ok() {
			return false;
		}
		let Ok(index_text) = resp.text().await else {
			return false;
		};

		let mut map: BTreeMap<String, Vec<String>> = BTreeMap::new();
		let mut snapshot = String::new();

		for line in index_text.lines() {
			let Some((lang_id, rel_path)) = line.split_once('\t') else {
				continue;
			};
			let url = format!("{DEV_LOCALES_BASE}/{rel_path}");
			let Ok(file_resp) = gloo_net::http::Request::get(&url).send().await else {
				continue;
			};
			if !file_resp.ok() {
				continue;
			}
			let Ok(content) = file_resp.text().await else {
				continue;
			};

			snapshot.push_str(lang_id);
			snapshot.push(':');
			snapshot.push_str(&content);
			snapshot.push('\0');

			map.entry(lang_id.to_string()).or_default().push(content);
		}

		let snap_lock = LAST_SNAPSHOT.get_or_init(|| RwLock::new(String::new()));
		if *snap_lock.read().unwrap() == snapshot {
			return false;
		}
		*snap_lock.write().unwrap() = snapshot;

		let mut result = Vec::with_capacity(map.len());
		for (lang_id, files) in map {
			let mut sources = Vec::with_capacity(files.len());
			for content in files {
				sources.push(&*Box::leak(content.into_boxed_str()));
			}
			result.push(EmbeddedLocale {
				lang_id: Box::leak(lang_id.into_boxed_str()),
				sources: Box::leak(sources.into_boxed_slice()),
			});
		}

		let leaked_slice: &'static [EmbeddedLocale] = Box::leak(result.into_boxed_slice());
		*store().write().unwrap() = Some(leaked_slice);
		revision().bump();
		true
	}
}

#[cfg(all(debug_assertions, not(target_arch = "wasm32")))]
pub use dev_runtime::current_revision;

#[cfg(all(debug_assertions, target_arch = "wasm32"))]
pub use web_dev_runtime::{current_revision, poll_updates};

pub fn all_locales() -> impl AsRef<[EmbeddedLocale]> {
	#[cfg(all(not(debug_assertions), not(target_arch = "wasm32")))]
	{
		embedded::all_locales()
	}
	#[cfg(all(debug_assertions, not(target_arch = "wasm32")))]
	{
		dev_runtime::all_locales()
	}
	#[cfg(all(debug_assertions, target_arch = "wasm32"))]
	{
		web_dev_runtime::all_locales()
	}
	#[cfg(all(not(debug_assertions), target_arch = "wasm32"))]
	{
		embedded::all_locales()
	}
}
