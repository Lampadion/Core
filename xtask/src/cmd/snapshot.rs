// SPDX-FileCopyrightText: © 2026 Yalla Nkardaz
// SPDX-License-Identifier: MPL-2.0

use crate::tasks::snapshot;
use crate::util::Res;

pub fn help() -> String {
	"cargo xtask snapshot\n\
     \n\
     Writes the workspace tree to workspace-snapshot.txt at the repository root,\n\
     in the format:\n\
     \n\
     YYYY/MM/DD\n\
     <tree>\n\
     \n\
     The file set comes from git: tracked and non-ignored untracked files are\n\
     included (like `git ls-files` + `git ls-files --others --exclude-standard`).\n\
     Anything covered by .gitignore (including target/) is left out of the snapshot."
		.into()
}

pub fn run(_args: impl Iterator<Item = String>) -> Res<()> {
	let path = snapshot::write()?;
	println!("Done: {}", path.display());
	Ok(())
}
