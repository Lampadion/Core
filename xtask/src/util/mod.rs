// SPDX-FileCopyrightText: © 2026 Yalla Nkardaz
// SPDX-License-Identifier: MPL-2.0

pub mod time;

use std::{
	env,
	error::Error,
	fs, io,
	path::{Path, PathBuf},
	process::Command,
};

pub type Res<T> = Result<T, Box<dyn Error>>;

pub const EXE: &str = env::consts::EXE_SUFFIX;

pub fn workspace_root() -> Res<PathBuf> {
	Path::new(env!("CARGO_MANIFEST_DIR"))
		.parent()
		.map(Path::to_path_buf)
		.ok_or_else(|| "unable to determine workspace root".into())
}

pub fn copy_binary(target_dir: &Path, name: &str, dst_dir: &Path, required: bool) -> Res<()> {
	let file = format!("{name}{EXE}");
	let src = target_dir.join(&file);
	if src.is_file() {
		fs::copy(&src, dst_dir.join(&file))?;
		Ok(())
	} else if required {
		Err(format!("binary not found {}", src.display()).into())
	} else {
		eprintln!("warning: {} not found, skipping", src.display());
		Ok(())
	}
}

pub fn copy_dir(src: &Path, dst: &Path) -> io::Result<()> {
	fs::create_dir_all(dst)?;
	for entry in fs::read_dir(src)? {
		let entry = entry?;
		let from = entry.path();
		let to = dst.join(entry.file_name());
		if entry.file_type()?.is_dir() {
			copy_dir(&from, &to)?;
		} else {
			fs::copy(&from, &to)?;
		}
	}
	Ok(())
}

pub fn copy_dir_or_warn(src: &Path, dst: &Path) -> Res<()> {
	if src.is_dir() {
		copy_dir(src, dst)?;
	} else {
		eprintln!(
			"warning: {} not found, creating empty directory",
			src.display()
		);
		fs::create_dir_all(dst)?;
	}
	Ok(())
}

pub fn dx(app_dir: &Path, args: &[&str], extra: impl Iterator<Item = String>) -> Res<()> {
	let status = Command::new("dx")
		.current_dir(app_dir)
		.args(args)
		.args(extra)
		.status()
		.map_err(|e| format!("failed to start Dioxus CLI (`dx`): {e}"))?;
	if status.success() {
		Ok(())
	} else {
		Err(format!("`dx {}` failed with an error", args.join(" ")).into())
	}
}
