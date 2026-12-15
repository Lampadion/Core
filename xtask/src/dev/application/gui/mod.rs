// SPDX-FileCopyrightText: © 2026 Yalla Nkardaz
// SPDX-License-Identifier: MPL-2.0

mod paths;

use crate::util::{Res, dx};

pub use paths::GuiPaths;

pub fn run(args: impl Iterator<Item = String>) -> Res<()> {
	let paths = GuiPaths::new()?;
	dx(
		&paths.app_dir,
		&["serve", "--desktop", "--package", paths::GUI_PACKAGE],
		args,
	)
}
