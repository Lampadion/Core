// SPDX-FileCopyrightText: © 2026 Yalla Nkardaz
// SPDX-License-Identifier: MPL-2.0

use std::fs;
use std::path::{Path, PathBuf};

use super::paths::DevPaths;

pub fn compile_all(paths: &DevPaths) {
	let options = grass::Options::default()
		.style(grass::OutputStyle::Expanded)
		.load_path(&paths.styles_src);

	compile_dir_recursive(
		&paths.styles_src,
		&paths.styles_src,
		&paths.dev_styles_out,
		&options,
	);
}

fn compile_dir_recursive(dir: &Path, root: &Path, out_root: &Path, options: &grass::Options) {
	let Ok(entries) = fs::read_dir(dir) else {
		return;
	};

	for entry in entries.flatten() {
		let path = entry.path();
		if path.is_dir() {
			compile_dir_recursive(&path, root, out_root, options);
			continue;
		}

		let is_scss = path.extension().is_some_and(|ext| ext == "scss");
		let is_partial = path
			.file_name()
			.and_then(|n| n.to_str())
			.is_some_and(|n| n.starts_with('_'));

		if !is_scss || is_partial {
			continue;
		}

		let css = match grass::from_path(&path, options) {
			Ok(c) => c,
			Err(e) => {
				eprintln!("[scss] failed to compile {:?}:\n{}", path, e);
				format!("/* SCSS ERROR in {}: {} */", path.display(), e)
			}
		};

		let Ok(rel_path) = path.strip_prefix(root) else {
			continue;
		};
		let dst: PathBuf = out_root.join(rel_path).with_extension("css");

		if let Some(parent) = dst.parent() {
			let _ = fs::create_dir_all(parent);
		}
		let _ = fs::write(&dst, css);
	}
}
