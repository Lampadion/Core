// SPDX-FileCopyrightText: © 2026 Yalla Nkardaz
// SPDX-License-Identifier: MPL-2.0

use crate::build::website;
use crate::util::Res;

pub fn help() -> String {
	"cargo xtask build-website [dx args]\n\
     \n\
     Builds a static version of the website (`dx bundle --web`, web-release profile).\n\
     Extra arguments are passed to dx as-is."
		.into()
}

pub fn run(args: impl Iterator<Item = String>) -> Res<()> {
	website::build(args)
}
