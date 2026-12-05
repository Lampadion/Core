// SPDX-FileCopyrightText: © 2026 Yalla Nkardaz
// SPDX-License-Identifier: MPL-2.0

mod locales;
mod paths;
mod resources;
mod scss;
mod server;
mod watcher;

use crate::shared::website::paths as shared;
use crate::util::{Res, dx};

pub use paths::DevPaths;

pub fn run(args: impl Iterator<Item = String>) -> Res<()> {
	let paths = DevPaths::new()?;

	scss::compile_all(&paths);
	locales::sync_all(&paths);
	resources::sync_flat(&paths.data_src, &paths.dev_data_out, "ron");
	resources::sync_flat(&paths.icons_src, &paths.dev_icons_out, "svg");

	server::spawn(shared::DEV_SERVER_ADDR, paths.base.dev_root.clone());

	watcher::spawn(paths.clone());

	dx(
		&paths.base.app_dir,
		&["serve", "--web", "--package", shared::WEB_PACKAGE],
		args,
	)
}
