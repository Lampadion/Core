// SPDX-FileCopyrightText: © 2026 Yalla Nkardaz
// SPDX-License-Identifier: MPL-2.0

use std::{path::Path, process::Command};

use crate::util::Res;

pub fn run_git(dir: &Path, args: &[&str]) -> Res<()> {
	let status = Command::new("git")
		.current_dir(dir)
		.args(args)
		.status()
		.map_err(|e| format!("failed to start `git` (is it installed and in PATH?): {e}"))?;
	if status.success() {
		Ok(())
	} else {
		Err(format!("`git {}` exited with an error", args.join(" ")).into())
	}
}

pub fn git_out(dir: &Path, args: &[&str]) -> Res<String> {
	let out = Command::new("git")
		.current_dir(dir)
		.args(args)
		.output()
		.map_err(|e| format!("failed to start `git` (is it installed and in PATH?): {e}"))?;
	if out.status.success() {
		Ok(String::from_utf8_lossy(&out.stdout).into_owned())
	} else {
		Err(format!("`git {}` exited with an error", args.join(" ")).into())
	}
}
