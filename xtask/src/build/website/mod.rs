// SPDX-FileCopyrightText: © 2026 Yalla Nkardaz
// SPDX-License-Identifier: MPL-2.0

mod bundle;
mod clean;
mod licenses;
mod paths;

use crate::util::Res;

pub use paths::BuildPaths;

pub fn build(args: impl Iterator<Item = String>) -> Res<()> {
	let paths = BuildPaths::new()?;

	clean::all(&paths);
	bundle::run(&paths, args)?;
	licenses::generate(&paths)
}
