// SPDX-FileCopyrightText: © 2026 Yalla Nkardaz
// SPDX-License-Identifier: MPL-2.0

use crate::cmd::{build_website, develop_gui, develop_website, publish_website, snapshot};

pub fn print() {
	let parts = [
		develop_gui::help(),
		develop_website::help(),
		build_website::help(),
		publish_website::help(),
		snapshot::help(),
	];
	println!("{}", parts.join("\n\n"));
}
