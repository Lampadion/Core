// SPDX-FileCopyrightText: © 2026 Yalla Nkardaz
// SPDX-License-Identifier: MPL-2.0

use crate::dev::website;
use crate::util::Res;

pub fn help() -> String {
	"cargo xtask develop-website [dx args]\n\
     \n\
     Runs `dx serve --web` for apps/web/lampadion-propylaion with live reload of\n\
     SCSS, FTL and RON (website) resources.\n\
     Extra arguments are passed to dx as-is."
		.into()
}

pub fn run(args: impl Iterator<Item = String>) -> Res<()> {
	website::run(args)
}
