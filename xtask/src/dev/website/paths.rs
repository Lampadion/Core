// SPDX-FileCopyrightText: © 2026 Yalla Nkardaz
// SPDX-License-Identifier: MPL-2.0

use std::path::PathBuf;

use crate::shared::website::paths as shared;
use crate::util::Res;

const STYLES_SRC_DIR: &str = "crates/presentation/lampadion-styles/styles";
const LOCALES_SRC_DIR: &str = "crates/services/lampadion-l10n/locale";
const DATA_WEB_SRC_DIR: &str = "crates/services/lampadion-data/data/website";
const ICONS_SRC_DIR: &str = "crates/presentation/lampadion-assets/assets/graphics/icons";

#[derive(Clone)]
pub struct DevPaths {
	pub base: shared::Paths,
	pub styles_src: PathBuf,
	pub dev_styles_out: PathBuf,
	pub locales_src: PathBuf,
	pub dev_locales_out: PathBuf,
	pub data_src: PathBuf,
	pub dev_data_out: PathBuf,
	pub icons_src: PathBuf,
	pub dev_icons_out: PathBuf,
}

impl DevPaths {
	pub fn new() -> Res<Self> {
		let base = shared::Paths::new()?;
		let root = &base.root;
		let dev_root = &base.dev_root;

		Ok(Self {
			styles_src: root.join(STYLES_SRC_DIR),
			dev_styles_out: dev_root.join("dev-styles"),
			locales_src: root.join(LOCALES_SRC_DIR),
			dev_locales_out: dev_root.join("dev-locales"),
			data_src: root.join(DATA_WEB_SRC_DIR),
			dev_data_out: dev_root.join("dev-data"),
			icons_src: root.join(ICONS_SRC_DIR),
			dev_icons_out: dev_root.join("dev-icons"),
			base,
		})
	}
}
