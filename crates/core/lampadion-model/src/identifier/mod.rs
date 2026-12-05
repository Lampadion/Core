// SPDX-FileCopyrightText: © 2026 Yalla Nkardaz
// SPDX-License-Identifier: MPL-2.0

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum IdentifierError {
	NonAscii,
}

impl std::fmt::Display for IdentifierError {
	fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		match self {
			Self::NonAscii => f.write_str("identifier must contain only ASCII characters"),
		}
	}
}

impl std::error::Error for IdentifierError {}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Identifier(String);

impl Identifier {
	pub fn new(value: impl Into<String>) -> Result<Self, IdentifierError> {
		let value = value.into();

		if !value.is_ascii() {
			return Err(IdentifierError::NonAscii);
		}

		Ok(Self(value))
	}

	pub fn as_str(&self) -> &str {
		&self.0
	}

	pub fn into_string(self) -> String {
		self.0
	}
}

impl Identifier {
	#[inline]
	fn split_parts(&self) -> (&str, &[u8]) {
		let raw = self.0.as_str();
		let split_idx = raw.find(':').map_or(0, |i| i + 1);
		let (prefix, rest) = raw.split_at(split_idx);

		(prefix, rest.as_bytes())
	}

	#[inline]
	fn has_unnormalized_bytes(rest: &[u8]) -> bool {
		rest.iter().any(|&b| matches!(b, b'-' | b'+'))
	}

	#[inline]
	fn write_normalized_rest(out: &mut String, prefix: &str, rest: &[u8]) {
		out.push_str(prefix);

		out.extend(rest.iter().map(|&b| {
			char::from(match b {
				b'-' | b'+' => b'_',
				other => other,
			})
		}));
	}

	#[inline]
	pub fn is_normalized(&self) -> bool {
		let (_, rest) = self.split_parts();
		!Self::has_unnormalized_bytes(rest)
	}

	pub fn normalize(&self) -> Self {
		Self(self.normalized_str().into_owned())
	}

	pub fn normalized_str(&self) -> std::borrow::Cow<'_, str> {
		let (prefix, rest) = self.split_parts();

		if !Self::has_unnormalized_bytes(rest) {
			return std::borrow::Cow::Borrowed(&self.0);
		}

		let mut normalized = String::with_capacity(self.0.len());
		Self::write_normalized_rest(&mut normalized, prefix, rest);

		std::borrow::Cow::Owned(normalized)
	}

	pub fn normalize_into(&self, out: &mut String) {
		let (prefix, rest) = self.split_parts();

		out.clear();
		out.reserve(self.0.len());

		if !Self::has_unnormalized_bytes(rest) {
			out.push_str(&self.0);
			return;
		}

		Self::write_normalized_rest(out, prefix, rest);
	}
}

impl AsRef<str> for Identifier {
	fn as_ref(&self) -> &str {
		self.as_str()
	}
}

impl std::str::FromStr for Identifier {
	type Err = IdentifierError;

	fn from_str(s: &str) -> Result<Self, Self::Err> {
		Self::new(s)
	}
}

impl std::fmt::Display for Identifier {
	fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		f.write_str(&self.0)
	}
}
