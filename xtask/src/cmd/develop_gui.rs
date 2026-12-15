// SPDX-FileCopyrightText: © 2026 Yalla Nkardaz
// SPDX-License-Identifier: MPL-2.0

use crate::dev::application::gui;
use crate::util::Res;

pub fn help() -> String {
	"cargo xtask develop-gui [dx args]\n\
     \n\
     Runs `dx serve --desktop` for apps/desktop/lampadion-gui.\n\
     Extra arguments are passed to dx as-is."
		.into()
}

pub fn run(args: impl Iterator<Item = String>) -> Res<()> {
	gui::run(args)
}
