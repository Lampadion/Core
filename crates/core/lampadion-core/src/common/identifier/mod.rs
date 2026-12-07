// SPDX-FileCopyrightText: © 2026 Yalla Nkardaz
// SPDX-License-Identifier: MPL-2.0

mod entry;
mod error;
mod macros;
mod name;
mod syntax;

pub use entry::NormalizedEntryIdentifier;
pub use error::IdentifierError;
pub use name::Name;
pub use syntax::{split_namespace, validate_qualified};
