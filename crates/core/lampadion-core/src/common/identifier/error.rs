// SPDX-FileCopyrightText: © 2026 Yalla Nkardaz
// SPDX-License-Identifier: MPL-2.0

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum IdentifierError {
	#[error("identifier is empty")]
	Empty,
	#[error("invalid character {ch:?} at byte {pos}")]
	InvalidChar { ch: char, pos: usize },
	#[error("more than one namespace separator, second one at byte {pos}")]
	ExtraColon { pos: usize },
	#[error("namespace is empty")]
	EmptyNamespace,
	#[error("local part is empty")]
	EmptyLocalPart,
	#[error("empty part at byte {pos}")]
	EmptyPart { pos: usize },
	#[error("skip marker `!` must be a whole identifier part (byte {pos})")]
	MisplacedSkipMarker { pos: usize },
}
