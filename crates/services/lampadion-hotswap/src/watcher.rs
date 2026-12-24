// SPDX-FileCopyrightText: © 2026 Yalla Nkardaz
// SPDX-License-Identifier: MPL-2.0

use std::path::Path;

use crate::filter::FileFilter;
use crate::revision::Revision;

pub struct DirWatcher {
	revision: Revision,
	#[cfg(not(target_arch = "wasm32"))]
	_watcher: Option<notify::RecommendedWatcher>,
}

impl DirWatcher {
	pub fn new(dir: impl AsRef<Path>, filter: FileFilter) -> Self {
		let revision = Revision::new();

		#[cfg(not(target_arch = "wasm32"))]
		let watcher = Self::spawn_native(dir.as_ref(), filter, revision.clone());

		Self {
			revision,
			#[cfg(not(target_arch = "wasm32"))]
			_watcher: watcher,
		}
	}

	#[cfg(not(target_arch = "wasm32"))]
	fn spawn_native(
		dir: &Path,
		filter: FileFilter,
		revision: Revision,
	) -> Option<notify::RecommendedWatcher> {
		use notify::{RecursiveMode, Watcher};

		if !dir.exists() {
			return None;
		}

		let mut watcher = notify::recommended_watcher(move |res: notify::Result<notify::Event>| {
			let Ok(event) = res else { return };
			if !(event.kind.is_modify() || event.kind.is_create() || event.kind.is_remove()) {
				return;
			}

			if event.paths.iter().any(|p| filter.matches(p)) {
				revision.bump();
			}
		})
		.ok()?;

		watcher.watch(dir, RecursiveMode::Recursive).ok()?;
		Some(watcher)
	}

	#[inline]
	pub fn revision(&self) -> &Revision {
		&self.revision
	}

	#[inline]
	pub fn current_revision(&self) -> u64 {
		self.revision.current()
	}
}
