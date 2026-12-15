// SPDX-FileCopyrightText: © 2026 Yalla Nkardaz
// SPDX-License-Identifier: MPL-2.0

use std::process::Command;

use crate::util::Res;

use super::paths::BuildPaths;

pub fn generate(paths: &BuildPaths) -> Res<()> {
	if !paths.base.public.is_dir() {
		return Err(
			format!(
				"{} not found: dx bundle did not create the dist",
				paths.base.public.display()
			)
			.into(),
		);
	}

	let status = Command::new("cargo")
		.current_dir(&paths.base.root)
		.args(["about", "generate"])
		.arg("--manifest-path")
		.arg(&paths.about_manifest)
		.arg("--config")
		.arg(&paths.about_config)
		.arg("--output-file")
		.arg(&paths.licenses_out)
		.arg(paths.about_template)
		.status()
		.map_err(|e| format!("failed to start cargo-about (cargo install cargo-about): {e}"))?;

	if !status.success() {
		return Err(format!("cargo about exited with status {status}").into());
	}

	println!("Licenses written to {}", paths.licenses_out.display());
	Ok(())
}
