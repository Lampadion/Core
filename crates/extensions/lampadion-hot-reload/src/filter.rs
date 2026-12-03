// SPDX-FileCopyrightText: © 2026 Yalla Nkardaz
// SPDX-License-Identifier: MPL-2.0

use std::path::Path;

#[derive(Debug, Clone, Copy)]
pub struct FileFilter {
	extensions: &'static [&'static str],
}

impl FileFilter {
	#[inline]
	pub const fn by_extensions(extensions: &'static [&'static str]) -> Self {
		Self { extensions }
	}

	pub fn matches(&self, path: &Path) -> bool {
		let Some(file_name) = path.file_name().and_then(|n| n.to_str()) else {
			return false;
		};

		if file_name.ends_with('~') || file_name.ends_with(".tmp") || file_name.starts_with(".#") {
			return false;
		}

		if self.extensions.is_empty() {
			return true;
		}

		path
			.extension()
			.and_then(|ext| ext.to_str())
			.is_some_and(|ext| self.extensions.contains(&ext))
	}
}
