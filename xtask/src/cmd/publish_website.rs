// SPDX-FileCopyrightText: © 2026 Yalla Nkardaz
// SPDX-License-Identifier: MPL-2.0

use crate::tasks::publish_website::{self, Opts};
use crate::util::Res;

pub fn help() -> String {
	"cargo xtask publish-website [--build] [--message <text>] [--repo <url>]\n\
     \n\
     --build            run web-dist first\n\
     --message <text>   commit message (default: \"Update website (Core <hash>)\")\n\
     --repo <url>       use another repository instead of Lampadion/Lampadion.github.io\n\
     \n\
     Publishes as a single commit: branch history is not kept (force push)."
		.into()
}

pub fn run(mut args: impl Iterator<Item = String>) -> Res<()> {
	let opts = parse(&mut args)?;
	publish_website::publish(opts)
}

fn parse(args: &mut impl Iterator<Item = String>) -> Res<Opts> {
	let mut opts = Opts::default();
	while let Some(a) = args.next() {
		match a.as_str() {
			"--build" => opts.build = true,
			"-m" | "--message" => {
				opts.message = Some(args.next().ok_or("--message requires a commit message")?);
			}
			"--repo" => {
				opts.repo = args.next().ok_or("--repo requires a repository URL")?;
			}
			other => return Err(format!("unknown argument `{other}`").into()),
		}
	}
	Ok(opts)
}
