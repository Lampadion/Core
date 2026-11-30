// SPDX-FileCopyrightText: © 2026 Yalla Nkardaz
// SPDX-License-Identifier: MPL-2.0

use serde::{Deserialize, Serialize};

use lampadion_encoding::code_page::CodePage;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Representation {
	pub r#type: RepresentationType,
	pub value: RepresentationValue,

	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub packages: Option<Vec<Package>>,

	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub code_pages: Option<Vec<CodePage>>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum RepresentationType {
	HtmlCharacterReference,
	LaTeX,
	Typst,
	MsWindowsAltCode,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum RepresentationValue {
	Dec(String),
	Hex(String),
	Named(String),
	Math(String),
	Text(String),
	Typst(String),
	AltCode(String),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Package(pub String);
