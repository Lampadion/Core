// SPDX-FileCopyrightText: © 2026 Yalla Nkardaz
// SPDX-License-Identifier: MPL-2.0

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use crate::git;
use crate::util::{Res, workspace_root};

pub const OUT_FILE: &str = "codebase.dump.rs";

#[derive(Debug, Clone, Default)]
pub struct Opts {
	pub crate_name: Option<String>,
	pub preserve_comments: bool,
}

pub fn build_text(opts: &Opts) -> Res<String> {
	let root = workspace_root()?;
	let files = rs_files(&root)?;
	let files = filter_by_crate(files, opts.crate_name.as_deref())?;

	if files.is_empty() {
		return Err(match &opts.crate_name {
			Some(name) => format!("no .rs files found in crate `{name}`").into(),
			None => "no .rs files found".into(),
		});
	}

	let mut out = String::new();
	for (i, rel) in files.iter().enumerate() {
		if i > 0 {
			out.push('\n');
		}
		out.push_str("// ");
		out.push_str(rel);
		out.push('\n');
		let abs = root.join(rel);
		let content = match std::fs::read_to_string(&abs) {
			Ok(c) => c,
			Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
				eprintln!("warning: skipping {rel:?} (in git index but missing on disk)");
				continue;
			}
			Err(e) => return Err(e.into()),
		};
		let content = if opts.preserve_comments {
			content
		} else {
			drop_blank_lines(&strip_comments(&content))
		};
		out.push_str(&content);
		if !content.ends_with('\n') {
			out.push('\n');
		}
	}
	Ok(out)
}

pub fn write(opts: &Opts) -> Res<PathBuf> {
	let text = build_text(opts)?;
	let file_name = match &opts.crate_name {
		Some(name) => format!("{name}.dump.rs"),
		None => OUT_FILE.to_string(),
	};
	let path = workspace_root()?.join(file_name);
	std::fs::write(&path, text)?;
	Ok(path)
}

fn rs_files(root: &Path) -> Res<BTreeSet<String>> {
	let tracked = git::git_out(root, &["ls-files", "-z"])?;
	let untracked = git::git_out(root, &["ls-files", "-z", "--others", "--exclude-standard"])?;
	Ok(
		tracked
			.split('\0')
			.chain(untracked.split('\0'))
			.filter(|s| !s.is_empty() && s.ends_with(".rs"))
			.map(str::to_owned)
			.collect(),
	)
}

fn filter_by_crate(files: BTreeSet<String>, crate_name: Option<&str>) -> Res<BTreeSet<String>> {
	let Some(name) = crate_name else {
		return Ok(files);
	};
	let marker = format!("/{name}/");
	let prefix = format!("{name}/");
	let filtered: BTreeSet<String> = files
		.into_iter()
		.filter(|p| p.contains(&marker) || p.starts_with(&prefix))
		.collect();
	if filtered.is_empty() {
		return Err(format!("crate `{name}` matched no .rs files").into());
	}
	Ok(filtered)
}

fn strip_comments(src: &str) -> String {
	let bytes = src.as_bytes();
	let mut out = String::with_capacity(src.len());
	let mut i = 0;
	let n = bytes.len();

	while i < n {
		let c = bytes[i];

		if c == b'/' && i + 1 < n && bytes[i + 1] == b'*' {
			let mut depth = 1usize;
			i += 2;
			while i < n && depth > 0 {
				if i + 1 < n && bytes[i] == b'/' && bytes[i + 1] == b'*' {
					depth += 1;
					i += 2;
				} else if i + 1 < n && bytes[i] == b'*' && bytes[i + 1] == b'/' {
					depth -= 1;
					i += 2;
				} else {
					if bytes[i] == b'\n' {
						out.push('\n');
					}
					i += 1;
				}
			}
			continue;
		}

		if c == b'/' && i + 1 < n && bytes[i + 1] == b'/' {
			i += 2;
			while i < n && bytes[i] != b'\n' {
				i += 1;
			}
			continue;
		}

		if c == b'r' || c == b'b' {
			if let Some(end) = raw_string_end(bytes, i) {
				out.push_str(&src[i..end]);
				i = end;
				continue;
			}
		}

		if c == b'"' || (c == b'b' && i + 1 < n && bytes[i + 1] == b'"') {
			let start = i;
			if c == b'b' {
				i += 1;
			}
			i += 1;
			while i < n {
				match bytes[i] {
					b'\\' => i += 2,
					b'"' => {
						i += 1;
						break;
					}
					_ => i += 1,
				}
			}
			out.push_str(&src[start..i.min(n)]);
			continue;
		}

		if c == b'\'' {
			if let Some(end) = char_literal_end(bytes, i) {
				out.push_str(&src[i..end]);
				i = end;
				continue;
			}
		}

		out.push(c as char);
		i += 1;
	}

	out
}

fn raw_string_end(bytes: &[u8], start: usize) -> Option<usize> {
	let mut i = start;
	if bytes.get(i) == Some(&b'b') {
		i += 1;
	}
	if bytes.get(i) != Some(&b'r') {
		return None;
	}
	i += 1;
	let mut hashes = 0usize;
	while bytes.get(i) == Some(&b'#') {
		hashes += 1;
		i += 1;
	}
	if bytes.get(i) != Some(&b'"') {
		return None;
	}
	i += 1;
	loop {
		if i >= bytes.len() {
			return Some(bytes.len());
		}
		if bytes[i] == b'"' {
			let mut j = i + 1;
			let mut k = 0;
			while k < hashes && bytes.get(j) == Some(&b'#') {
				j += 1;
				k += 1;
			}
			if k == hashes {
				return Some(j);
			}
		}
		i += 1;
	}
}

fn char_literal_end(bytes: &[u8], start: usize) -> Option<usize> {
	let mut i = start + 1;
	if i >= bytes.len() {
		return None;
	}
	if bytes[i] == b'\\' {
		i += 2;
		if bytes.get(i) == Some(&b'\'') {
			return Some(i + 1);
		}
		return None;
	}
	let ch_start = i;
	let lead = bytes[i];
	let len = if lead < 0x80 {
		1
	} else if lead >> 5 == 0b110 {
		2
	} else if lead >> 4 == 0b1110 {
		3
	} else if lead >> 3 == 0b11110 {
		4
	} else {
		return None;
	};
	i += len;
	if i >= bytes.len() || ch_start == start + 1 && bytes.get(i) != Some(&b'\'') {
		return None;
	}
	if bytes.get(i) == Some(&b'\'') {
		Some(i + 1)
	} else {
		None
	}
}

fn drop_blank_lines(src: &str) -> String {
	let mut out = String::with_capacity(src.len());
	for line in src.split_inclusive('\n') {
		let trimmed = line.trim_end_matches('\n').trim();
		if trimmed.is_empty() {
			continue;
		}
		out.push_str(line);
	}
	out
}
