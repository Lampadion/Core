// SPDX-FileCopyrightText: © 2026 Yalla Nkardaz
// SPDX-License-Identifier: MPL-2.0

use std::fmt;
use std::ops::Deref;

#[cfg(all(debug_assertions, not(target_arch = "wasm32")))]
mod dev_runtime {
	use std::path::Path;
	use std::sync::OnceLock;

	use lampadion_hot_reload::{DirWatcher, FileFilter, HotCell};

	static STYLES_WATCHER: OnceLock<DirWatcher> = OnceLock::new();

	pub fn watcher() -> &'static DirWatcher {
		STYLES_WATCHER.get_or_init(|| {
			let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("styles");
			DirWatcher::new(root, FileFilter::by_extensions(&["scss"]))
		})
	}

	type SheetLoader = Box<dyn Fn() -> &'static str + Send + Sync>;

	pub struct DevSheet {
		rel_path: &'static str,
		cell: OnceLock<HotCell<&'static str, SheetLoader>>,
	}

	impl DevSheet {
		pub const fn new(rel_path: &'static str) -> Self {
			Self {
				rel_path,
				cell: OnceLock::new(),
			}
		}

		pub fn get(&self) -> &'static str {
			let w = watcher();
			let rel_path = self.rel_path;

			let cell = self.cell.get_or_init(|| {
				HotCell::new(Box::new(move || {
					let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("styles");
					let src = root.join(format!("{rel_path}.scss"));
					let options = grass::Options::default()
						.style(grass::OutputStyle::Expanded)
						.load_path(&root);

					let css = grass::from_path(&src, &options)
						.unwrap_or_else(|e| format!("/* SCSS ERROR in {rel_path}: {e} */"));
					Box::leak(css.into_boxed_str())
				}))
			});

			cell.get_copied(w.revision())
		}
	}

	pub fn current_revision() -> u64 {
		watcher().current_revision()
	}
}

#[cfg(all(debug_assertions, target_arch = "wasm32"))]
mod web_dev_runtime {
	use lampadion_hot_reload::WebAssetStore;

	static STYLES: WebAssetStore = WebAssetStore::new("http://127.0.0.1:41730/dev-styles");

	pub fn resolve(rel_path: &'static str, embedded: &'static str) -> &'static str {
		STYLES.get(rel_path, embedded)
	}

	pub async fn refresh(rel_path: &'static str) -> bool {
		STYLES.refresh(rel_path).await
	}

	pub fn current_revision() -> u64 {
		STYLES.current_revision()
	}
}

#[cfg(all(debug_assertions, not(target_arch = "wasm32")))]
pub use dev_runtime::current_revision;

#[cfg(all(debug_assertions, target_arch = "wasm32"))]
pub use web_dev_runtime::{current_revision, refresh};

pub struct StyleSheet {
	#[cfg(not(any(
		all(debug_assertions, not(target_arch = "wasm32")),
		all(debug_assertions, target_arch = "wasm32"),
	)))]
	css: &'static str,

	#[cfg(all(debug_assertions, not(target_arch = "wasm32")))]
	dev: dev_runtime::DevSheet,

	#[cfg(all(debug_assertions, target_arch = "wasm32"))]
	css: &'static str,
	#[cfg(all(debug_assertions, target_arch = "wasm32"))]
	dev_path: &'static str,
	#[cfg(all(debug_assertions, target_arch = "wasm32"))]
	dev_url: &'static str,
}

impl StyleSheet {
	#[inline]
	pub fn as_str(&self) -> &'static str {
		#[cfg(not(any(
			all(debug_assertions, not(target_arch = "wasm32")),
			all(debug_assertions, target_arch = "wasm32"),
		)))]
		{
			self.css
		}
		#[cfg(all(debug_assertions, not(target_arch = "wasm32")))]
		{
			self.dev.get()
		}
		#[cfg(all(debug_assertions, target_arch = "wasm32"))]
		{
			web_dev_runtime::resolve(self.dev_path, self.css)
		}
	}

	#[cfg(all(debug_assertions, target_arch = "wasm32"))]
	#[inline]
	pub const fn dev_url(&self) -> &'static str {
		self.dev_url
	}
}

impl Deref for StyleSheet {
	type Target = str;

	#[inline]
	fn deref(&self) -> &Self::Target {
		self.as_str()
	}
}

impl PartialEq for StyleSheet {
	#[inline]
	fn eq(&self, other: &Self) -> bool {
		std::ptr::eq(self.as_str(), other.as_str())
	}
}

impl Eq for StyleSheet {}

impl fmt::Display for StyleSheet {
	#[inline]
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		f.write_str(self.as_str())
	}
}

#[cfg(all(debug_assertions, not(target_arch = "wasm32")))]
macro_rules! scss {
	($name:ident, $path:literal) => {
		pub static $name: crate::StyleSheet = crate::StyleSheet {
			dev: crate::dev_runtime::DevSheet::new($path),
		};
	};
}

#[cfg(all(debug_assertions, target_arch = "wasm32"))]
macro_rules! scss {
	($name:ident, $path:literal) => {
		pub static $name: crate::StyleSheet = crate::StyleSheet {
			css: include_str!(concat!(env!("OUT_DIR"), "/", $path, ".css")),
			dev_path: concat!($path, ".css"),
			dev_url: concat!("http://127.0.0.1:41730/dev-styles/", $path, ".css"),
		};
	};
}

#[cfg(not(debug_assertions))]
macro_rules! scss {
	($name:ident, $path:literal) => {
		pub static $name: crate::StyleSheet = crate::StyleSheet {
			css: include_str!(concat!(env!("OUT_DIR"), "/", $path, ".css")),
		};
	};
}

#[cfg(any(feature = "desktop", feature = "propylaion"))]
pub mod desktop;

pub mod shared;

#[cfg(feature = "web")]
pub mod web;
