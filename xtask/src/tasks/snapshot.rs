// SPDX-FileCopyrightText: © 2026 Yalla Nkardaz
// SPDX-License-Identifier: MPL-2.0

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use crate::git;
use crate::tree;
use crate::util::time;
use crate::util::{Res, workspace_root};

pub const OUT_FILE: &str = "workspace-snapshot.txt";

pub fn build_text() -> Res<String> {
	let root = workspace_root()?;
	let date = time::today_ymd()?;
	let files = visible_files(&root)?;

	let mut out = String::new();
	out.push_str(&date);
	out.push('\n');
	tree::render(&files, &mut out);
	Ok(out)
}

pub fn write() -> Res<PathBuf> {
	let text = build_text()?;
	let path = workspace_root()?.join(OUT_FILE);
	std::fs::write(&path, text)?;
	Ok(path)
}

fn visible_files(root: &Path) -> Res<BTreeSet<String>> {
	let tracked = git::git_out(root, &["ls-files", "-z"])?;
	let untracked = git::git_out(root, &["ls-files", "-z", "--others", "--exclude-standard"])?;
	Ok(
		tracked
			.split('\0')
			.chain(untracked.split('\0'))
			.filter(|s| !s.is_empty())
			.map(str::to_owned)
			.collect(),
	)
}
