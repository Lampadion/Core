// SPDX-FileCopyrightText: © 2026 Yalla Nkardaz
// SPDX-License-Identifier: MPL-2.0

use std::path::PathBuf;

use crate::util::{Res, workspace_root};

pub const GUI_APP_DIR: &str = "apps/desktop/lampadion-gui";
pub const GUI_PACKAGE: &str = "lampadion-gui";

pub struct GuiPaths {
	pub app_dir: PathBuf,
}

impl GuiPaths {
	pub fn new() -> Res<Self> {
		let root = workspace_root()?;
		Ok(Self {
			app_dir: root.join(GUI_APP_DIR),
		})
	}
}
