// SPDX-FileCopyrightText: © 2026 Yalla Nkardaz
// SPDX-License-Identifier: MPL-2.0

use std::path::PathBuf;

use crate::shared::website::paths as shared;
use crate::util::Res;

const DEV_STYLES_OUT_DIR: &str = "apps/web/lampadion-propylaion/public/dev-styles";
const DEV_LOCALES_OUT_DIR: &str = "apps/web/lampadion-propylaion/public/dev-locales";
const DEV_DATA_OUT_DIR: &str = "apps/web/lampadion-propylaion/public/dev-data";
const DEV_ICONS_OUT_DIR: &str = "apps/web/lampadion-propylaion/public/dev-icons";

const ABOUT_CONFIG: &str = "apps/web/about.toml";
const ABOUT_TEMPLATE: &str = "about.hbs";
const ABOUT_MANIFEST: &str = "apps/web/lampadion-propylaion/Cargo.toml";

pub struct BuildPaths {
	pub base: shared::Paths,
	pub dev_dirs: [PathBuf; 4],
	pub about_config: PathBuf,
	pub about_manifest: PathBuf,
	pub about_template: &'static str,
	pub licenses_out: PathBuf,
}

impl BuildPaths {
	pub fn new() -> Res<Self> {
		let base = shared::Paths::new()?;
		let root = &base.root;
		Ok(Self {
			dev_dirs: [
				root.join(DEV_STYLES_OUT_DIR),
				root.join(DEV_LOCALES_OUT_DIR),
				root.join(DEV_DATA_OUT_DIR),
				root.join(DEV_ICONS_OUT_DIR),
			],
			about_config: root.join(ABOUT_CONFIG),
			about_manifest: root.join(ABOUT_MANIFEST),
			about_template: ABOUT_TEMPLATE,
			licenses_out: base.public.join(shared::LICENSES_FILE),
			base,
		})
	}
}
