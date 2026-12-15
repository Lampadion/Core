// SPDX-FileCopyrightText: © 2026 Yalla Nkardaz
// SPDX-License-Identifier: MPL-2.0

use std::fs;
use std::path::Path;

pub(super) fn copy_rel(src: &Path, root: &Path, out_root: &Path) {
	let Ok(rel) = src.strip_prefix(root) else {
		return;
	};
	let dst = out_root.join(rel);
	if let Some(parent) = dst.parent() {
		let _ = fs::create_dir_all(parent);
	}
	let _ = fs::copy(src, dst);
}

pub(super) fn collect_by_ext(
	dir: &Path,
	root: &Path,
	out_root: &Path,
	target_ext: &str,
	out_list: &mut Vec<String>,
) {
	let Ok(entries) = fs::read_dir(dir) else {
		return;
	};

	for entry in entries.flatten() {
		let path = entry.path();
		if path.is_dir() {
			collect_by_ext(&path, root, out_root, target_ext, out_list);
			continue;
		}

		if path.extension().is_some_and(|ext| ext == target_ext) {
			copy_rel(&path, root, out_root);
			if let Ok(rel) = path.strip_prefix(root)
				&& let Some(rel_str) = rel.to_str()
			{
				out_list.push(rel_str.to_string());
			}
		}
	}
}

pub fn sync_flat(root: &Path, out_root: &Path, ext: &str) {
	let mut files = Vec::new();
	collect_by_ext(root, root, out_root, ext, &mut files);
	files.sort();

	let mut index = String::new();
	for rel in &files {
		index.push_str(&rel.replace('\\', "/"));
		index.push('\n');
	}

	let _ = fs::create_dir_all(out_root);
	let _ = fs::write(out_root.join("index.tsv"), index);
}
