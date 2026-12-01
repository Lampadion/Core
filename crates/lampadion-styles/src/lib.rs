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
					let options = grass::Options::default().style(grass::OutputStyle::Expanded).load_path(&root);

					let css = grass::from_path(&src, &options).unwrap_or_else(|e| format!("/* SCSS ERROR in {rel_path}: {e} */"));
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

#[cfg(all(debug_assertions, not(target_arch = "wasm32")))]
pub use dev_runtime::current_revision;

pub struct StyleSheet(
	#[cfg(not(all(debug_assertions, not(target_arch = "wasm32"))))] &'static str,
	#[cfg(all(debug_assertions, not(target_arch = "wasm32")))] dev_runtime::DevSheet,
);

impl StyleSheet {
	#[inline]
	pub fn as_str(&self) -> &'static str {
		#[cfg(not(all(debug_assertions, not(target_arch = "wasm32"))))]
		{
			self.0
		}
		#[cfg(all(debug_assertions, not(target_arch = "wasm32")))]
		{
			self.0.get()
		}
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

#[cfg(not(all(debug_assertions, not(target_arch = "wasm32"))))]
macro_rules! scss {
	($name:ident, $path:literal) => {
		pub static $name: crate::StyleSheet = crate::StyleSheet(include_str!(concat!(env!("OUT_DIR"), "/", $path, ".css")));
	};
}

#[cfg(all(debug_assertions, not(target_arch = "wasm32")))]
macro_rules! scss {
	($name:ident, $path:literal) => {
		pub static $name: crate::StyleSheet = crate::StyleSheet(crate::dev_runtime::DevSheet::new($path));
	};
}

pub mod desktop;
pub mod shared;
pub mod website;
