// SPDX-FileCopyrightText: © 2026 Yalla Nkardaz
// SPDX-License-Identifier: MPL-2.0

use std::fs;

use super::paths::BuildPaths;

pub fn all(paths: &BuildPaths) {
	for dir in &paths.dev_dirs {
		if dir.exists() {
			let _ = fs::remove_dir_all(dir);
		}
	}
	if paths.base.public.exists() {
		let _ = fs::remove_dir_all(&paths.base.public);
	}
}
