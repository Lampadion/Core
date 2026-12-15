// SPDX-FileCopyrightText: © 2026 Yalla Nkardaz
// SPDX-License-Identifier: MPL-2.0

use std::{env, fs, path::Path};

fn main() {
	let is_debug = env::var("PROFILE").as_deref() == Ok("debug");
	let is_wasm = env::var("CARGO_CFG_TARGET_ARCH").as_deref() == Ok("wasm32");

	if is_debug && !is_wasm {
		return;
	}

	let out_dir = env::var("OUT_DIR").expect("OUT_DIR is not set");
	let styles_root = Path::new("styles");

	let options = grass::Options::default()
		.style(grass::OutputStyle::Compressed)
		.load_path(styles_root);

	compile_dir(styles_root, styles_root, Path::new(&out_dir), &options);
}

fn compile_dir(dir: &Path, root: &Path, out_root: &Path, options: &grass::Options) {
	println!("cargo:rerun-if-changed={}", dir.display());

	let Ok(entries) = fs::read_dir(dir) else {
		return;
	};

	for entry in entries.flatten() {
		let path = entry.path();

		if path.is_dir() {
			compile_dir(&path, root, out_root, options);
			continue;
		}

		println!("cargo:rerun-if-changed={}", path.display());

		let is_scss = path.extension().is_some_and(|ext| ext == "scss");
		let is_partial = path
			.file_name()
			.and_then(|n| n.to_str())
			.is_some_and(|n| n.starts_with('_'));

		if !is_scss || is_partial {
			continue;
		}

		let css = grass::from_path(&path, options)
			.unwrap_or_else(|e| panic!("SCSS compile error in {:?}:\n{}", path, e));

		let rel_path = path.strip_prefix(root).unwrap();
		let dst = out_root.join(rel_path).with_extension("css");

		if let Some(parent) = dst.parent() {
			fs::create_dir_all(parent).unwrap();
		}
		fs::write(&dst, css).unwrap();
	}
}
