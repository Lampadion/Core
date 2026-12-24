// SPDX-FileCopyrightText: © 2026 Yalla Nkardaz
// SPDX-License-Identifier: MPL-2.0

//! Dev-only asset store for the wasm target.
//!
//! On wasm there is no `std::fs` and no `notify`, so "hot reload" means
//! fetching a fresh copy of an asset from the dev server over HTTP and
//! serving it from a process-wide cache. The store keeps a [`Revision`]
//! so that UI code can re-render when an asset actually changes.
//!
//! Intended for `develop-website`: `xtask` writes SCSS/FTL/RON/SVG to
//! `dev-*` directories, the wasm bundle fetches them via [`WebAssetStore::refresh`].

use std::collections::HashMap;
use std::sync::{OnceLock, RwLock};

use crate::revision::Revision;

pub struct WebAssetStore {
	base_url: &'static str,
	revision: OnceLock<Revision>,
	cache: OnceLock<RwLock<HashMap<&'static str, &'static str>>>,
}

impl WebAssetStore {
	pub const fn new(base_url: &'static str) -> Self {
		Self {
			base_url,
			revision: OnceLock::new(),
			cache: OnceLock::new(),
		}
	}

	fn revision(&self) -> &Revision {
		self.revision.get_or_init(Revision::new)
	}

	fn cache(&self) -> &RwLock<HashMap<&'static str, &'static str>> {
		self.cache.get_or_init(|| RwLock::new(HashMap::new()))
	}

	pub fn get(&self, rel_path: &'static str, fallback: &'static str) -> &'static str {
		self
			.cache()
			.read()
			.ok()
			.and_then(|map| map.get(rel_path).copied())
			.unwrap_or(fallback)
	}

	pub async fn refresh(&self, rel_path: &'static str) -> bool {
		let url = format!("{}/{}", self.base_url, rel_path);
		let Ok(resp) = gloo_net::http::Request::get(&url).send().await else {
			return false;
		};
		if !resp.ok() {
			return false;
		}
		let Ok(text) = resp.text().await else {
			return false;
		};

		let leaked: &'static str = Box::leak(text.into_boxed_str());

		let mut map = match self.cache().write() {
			Ok(map) => map,
			Err(_) => return false,
		};

		if map.get(rel_path).copied() == Some(leaked) {
			return false;
		}

		map.insert(rel_path, leaked);
		self.revision().bump();
		true
	}

	pub fn current_revision(&self) -> u64 {
		self.revision().current()
	}
}
