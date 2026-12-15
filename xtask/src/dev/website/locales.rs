// SPDX-FileCopyrightText: © 2026 Yalla Nkardaz
// SPDX-License-Identifier: MPL-2.0

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use super::paths::DevPaths;
use super::resources::{collect_by_ext, copy_rel};

pub fn sync_all(paths: &DevPaths) {
	sync(&paths.locales_src, &paths.dev_locales_out);
}

fn sync(root: &Path, out_root: &Path) {
	let mut map: BTreeMap<String, Vec<String>> = BTreeMap::new();

	if let Ok(entries) = fs::read_dir(root) {
		for entry in entries.flatten() {
			let path = entry.path();
			let Some(name) = path.file_name().and_then(|n| n.to_str()) else {
				continue;
			};

			if path.is_file() && path.extension().is_some_and(|ext| ext == "ftl") {
				let lang_id = path.file_stem().unwrap().to_str().unwrap().to_string();
				copy_rel(&path, root, out_root);
				map.entry(lang_id).or_default().push(name.to_string());
			} else if path.is_dir() {
				let lang_id = name.to_string();
				collect_by_ext(
					&path,
					root,
					out_root,
					"ftl",
					map.entry(lang_id).or_default(),
				);
			}
		}
	}

	for files in map.values_mut() {
		files.sort();
	}

	let mut index = String::new();
	for (lang_id, files) in &map {
		for rel in files {
			let unix_rel = rel.replace('\\', "/");
			index.push_str(lang_id);
			index.push('\t');
			index.push_str(&unix_rel);
			index.push('\n');
		}
	}

	let _ = fs::create_dir_all(out_root);
	let _ = fs::write(out_root.join("index.tsv"), index);
}
