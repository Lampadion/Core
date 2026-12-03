// SPDX-FileCopyrightText: © 2026 Yalla Nkardaz
// SPDX-License-Identifier: MPL-2.0

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct CharacterEntryIdentifier {
	pub namespace: String,
	pub components: Vec<IdentifierComponent>,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum IdentifierComponent {
	Case(String),
	Type(String),
	CommonName(String),
	Modifier(String),
	Subnamespace(String),
	Name(String),
}
