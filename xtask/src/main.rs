// SPDX-FileCopyrightText: © 2026 Yalla Nkardaz
// SPDX-License-Identifier: MPL-2.0

mod build;
mod cmd;
mod dev;
mod git;
mod help;
mod shared;
mod tasks;
mod tree;
mod util;

use std::{env, process::ExitCode};

use util::Res;

fn main() -> ExitCode {
	match run() {
		Ok(()) => ExitCode::SUCCESS,
		Err(e) => {
			eprintln!("xtask: error: {e}");
			ExitCode::FAILURE
		}
	}
}

fn run() -> Res<()> {
	let mut args = env::args().skip(1);
	match args.next().as_deref() {
		Some("develop-gui") => cmd::develop_gui::run(args),
		Some("develop-website") => cmd::develop_website::run(args),
		Some("build-website") => cmd::build_website::run(args),
		Some("publish-website") => cmd::publish_website::run(args),
		Some("dump-codebase") => cmd::dump_codebase::run(args),
		Some("snapshot") => cmd::snapshot::run(args),
		Some("help" | "-h" | "--help") | None => {
			help::print();
			Ok(())
		}
		Some(other) => Err(format!("unknown command `{other}` (see `cargo xtask help`)").into()),
	}
}
