// SPDX-FileCopyrightText: © 2026 Yalla Nkardaz
// SPDX-License-Identifier: MPL-2.0

use std::fs;

use crate::git::{git_out, run_git};
use crate::shared::website::paths as shared;
use crate::util::{Res, copy_dir, workspace_root};

pub const PAGES_REPO: &str = "https://github.com/Lampadion/Lampadion.github.io.git";
pub const PAGES_BRANCH: &str = "main";

#[derive(Debug, Clone)]
pub struct Opts {
	pub build: bool,
	pub message: Option<String>,
	pub repo: String,
}

impl Default for Opts {
	fn default() -> Self {
		Self {
			build: false,
			message: None,
			repo: PAGES_REPO.into(),
		}
	}
}

pub fn publish(opts: Opts) -> Res<()> {
	let root = workspace_root()?;
	let website = shared::Paths::new()?;

	if opts.build {
		crate::build::website::build(std::iter::empty())?;
	}

	if !website.public.is_dir() {
		return Err(
			format!(
				"{} not found (run `cargo xtask build-website` first, or pass --build)",
				website.public.display()
			)
			.into(),
		);
	}

	let message = opts.message.unwrap_or_else(|| {
		let rev = git_out(&root, &["rev-parse", "--short", "HEAD"])
			.map(|s| s.trim().to_string())
			.unwrap_or_default();
		if rev.is_empty() {
			"Update website".to_string()
		} else {
			format!("Update website (Core {rev})")
		}
	});

	let work = root.join("target").join("publish-website");
	if work.exists() {
		fs::remove_dir_all(&work)?;
	}
	fs::create_dir_all(&work)?;
	run_git(&work, &["init"])?;
	run_git(
		&work,
		&[
			"symbolic-ref",
			"HEAD",
			&format!("refs/heads/{PAGES_BRANCH}"),
		],
	)?;
	run_git(&work, &["remote", "add", "origin", &opts.repo])?;

	let cname = git_out(&work, &["fetch", "--depth", "1", "origin", PAGES_BRANCH])
		.ok()
		.and_then(|_| git_out(&work, &["show", "FETCH_HEAD:CNAME"]).ok());

	copy_dir(&website.public, &work)?;
	if let Some(c) = cname {
		if !work.join("CNAME").exists() {
			fs::write(work.join("CNAME"), c)?;
		}
	}
	if !work.join(".nojekyll").exists() {
		fs::write(work.join(".nojekyll"), b"")?;
	}

	run_git(&work, &["add", "-A"])?;
	run_git(&work, &["commit", "-m", &message])?;
	run_git(&work, &["push", "--force", "origin", PAGES_BRANCH])?;

	println!(
		"Published as a single commit: {} ({PAGES_BRANCH})",
		opts.repo
	);
	Ok(())
}
