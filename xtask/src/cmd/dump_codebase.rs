// SPDX-FileCopyrightText: © 2026 Yalla Nkardaz
// SPDX-License-Identifier: MPL-2.0

use crate::tasks::dump_codebase::{self, Opts};
use crate::util::Res;

pub fn help() -> String {
	"cargo xtask dump-codebase [--crate <crate-name>] [--preserve-comments]\n\
     \n\
     Writes all tracked + non-ignored .rs files to codebase.dump.rs\n\
     (or <crate-name>.dump.rs with --crate) at the repository root.\n\
     \n\
     Format:\n\
     \n\
     // <path>\n\
     <file contents>\n\
     \n\
     // <path>\n\
     <file contents>\n\
     \n\
     --crate <crate-name>    restrict the dump to a single crate\n\
     --preserve-comments     keep comments from source files (stripped by default)"
		.into()
}

pub fn run(mut args: impl Iterator<Item = String>) -> Res<()> {
	let opts = parse(&mut args)?;
	let path = dump_codebase::write(&opts)?;
	println!("Done: {}", path.display());
	Ok(())
}

fn parse(args: &mut impl Iterator<Item = String>) -> Res<Opts> {
	let mut opts = Opts::default();
	while let Some(a) = args.next() {
		match a.as_str() {
			"--crate" => {
				let name = args.next().ok_or("--crate requires a crate name")?;
				opts.crate_name = Some(name);
			}
			"--preserve-comments" => opts.preserve_comments = true,
			other => return Err(format!("unknown argument `{other}`").into()),
		}
	}
	Ok(opts)
}
