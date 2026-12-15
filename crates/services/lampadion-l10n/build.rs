// SPDX-FileCopyrightText: © 2026 Yalla Nkardaz
// SPDX-License-Identifier: MPL-2.0

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::{env, fs};

fn main() {
	let is_debug = env::var("PROFILE").as_deref() == Ok("debug");
	let is_wasm = env::var("CARGO_CFG_TARGET_ARCH").as_deref() == Ok("wasm32");

	if is_debug && !is_wasm {
		return;
	}

	let out_dir = PathBuf::from(env::var("OUT_DIR").expect("OUT_DIR is not set"));
	let locales_root = Path::new("locale");

	println!("cargo:rerun-if-changed={}", locales_root.display());

	let mut locales: BTreeMap<String, Vec<String>> = BTreeMap::new();

	if let Ok(entries) = fs::read_dir(locales_root) {
		for entry in entries.flatten() {
			let path = entry.path();
			let Some(name) = path.file_name().and_then(|n| n.to_str()) else {
				continue;
			};

			if path.is_file() && path.extension().is_some_and(|ext| ext == "ftl") {
				let lang_id = path.file_stem().unwrap().to_str().unwrap().to_string();
				validate_and_copy(&path, locales_root, &out_dir);
				locales.entry(lang_id).or_default().push(name.to_string());
			} else if path.is_dir() {
				let lang_id = name.to_string();
				collect_dir(
					&path,
					locales_root,
					&out_dir,
					locales.entry(lang_id).or_default(),
				);
			}
		}
	}

	for files in locales.values_mut() {
		files.sort();
	}

	let mut code = String::from("pub static EMBEDDED_LOCALES: &[EmbeddedLocale] = &[\n");
	for (lang_id, files) in &locales {
		code.push_str(&format!(
			"\tEmbeddedLocale {{\n\t\tlang_id: {:?},\n\t\tsources: &[\n",
			lang_id
		));
		for rel in files {
			let unix_rel = rel.replace('\\', "/");
			code.push_str(&format!(
				"\t\t\tinclude_str!(concat!(env!(\"OUT_DIR\"), \"/{}\")),\n",
				unix_rel
			));
		}
		code.push_str("\t\t],\n\t},\n");
	}
	code.push_str("];\n");

	fs::write(out_dir.join("generated_locales.rs"), code).unwrap();
}

fn collect_dir(dir: &Path, root: &Path, out_root: &Path, out_list: &mut Vec<String>) {
	println!("cargo:rerun-if-changed={}", dir.display());

	let Ok(entries) = fs::read_dir(dir) else {
		return;
	};

	for entry in entries.flatten() {
		let path = entry.path();
		if path.is_dir() {
			collect_dir(&path, root, out_root, out_list);
			continue;
		}

		if path.extension().is_some_and(|ext| ext == "ftl") {
			validate_and_copy(&path, root, out_root);
			let rel = path
				.strip_prefix(root)
				.unwrap()
				.to_str()
				.unwrap()
				.to_string();
			out_list.push(rel);
		}
	}
}

fn validate_and_copy(src: &Path, root: &Path, out_root: &Path) {
	println!("cargo:rerun-if-changed={}", src.display());

	let content =
		fs::read_to_string(src).unwrap_or_else(|e| panic!("Failed to read FTL {:?}: {}", src, e));

	if let Err((_, errors)) = fluent_syntax::parser::parse(content.as_str()) {
		panic!("Fluent syntax error in {:?}:\n{:?}", src, errors);
	}

	let rel = src.strip_prefix(root).unwrap();
	let dst = out_root.join(rel);
	if let Some(parent) = dst.parent() {
		fs::create_dir_all(parent).unwrap();
	}
	fs::write(&dst, content).unwrap();
}
