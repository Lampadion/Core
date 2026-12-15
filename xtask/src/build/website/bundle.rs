// SPDX-FileCopyrightText: © 2026 Yalla Nkardaz
// SPDX-License-Identifier: MPL-2.0

use crate::shared::website::paths as shared;
use crate::util::{Res, dx};

use super::paths::BuildPaths;

const WEB_PROFILE: &str = "web-release";

pub fn run(paths: &BuildPaths, args: impl Iterator<Item = String>) -> Res<()> {
	dx(
		&paths.base.app_dir,
		&[
			"bundle",
			"--web",
			"--package",
			shared::WEB_PACKAGE,
			"--profile",
			WEB_PROFILE,
		],
		args,
	)
}
