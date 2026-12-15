// SPDX-FileCopyrightText: © 2026 Yalla Nkardaz
// SPDX-License-Identifier: MPL-2.0

use std::path::PathBuf;

use crate::util::{Res, workspace_root};

pub const WEB_APP_DIR: &str = "apps/web/lampadion-propylaion";
pub const WEB_PACKAGE: &str = "lampadion-propylaion";
pub const WEB_PUBLIC_DIR: &str = "target/dx/lampadion-propylaion/release/web/public";
pub const LICENSES_FILE: &str = "licenses.html";

pub const DEV_ROOT_DIR: &str = "target/xtask";

pub const DEV_SERVER_ADDR: &str = "127.0.0.1:41730";

pub const DEV_SERVER_BASE: &str = "http://127.0.0.1:41730";

#[derive(Clone)]
pub struct Paths {
	pub root: PathBuf,
	pub app_dir: PathBuf,
	pub public: PathBuf,
	pub dev_root: PathBuf,
}

impl Paths {
	pub fn new() -> Res<Self> {
		let root = workspace_root()?;
		Ok(Self {
			app_dir: root.join(WEB_APP_DIR),
			public: root.join(WEB_PUBLIC_DIR),
			dev_root: root.join(DEV_ROOT_DIR),
			root,
		})
	}
}
