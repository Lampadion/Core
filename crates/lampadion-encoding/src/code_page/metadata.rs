// SPDX-FileCopyrightText: © 2026 Yalla Nkardaz
// SPDX-License-Identifier: MPL-2.0

use super::CodePage;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CodePageFamily {
	Oem,
	Windows,
	EastAsian,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CodePageMetadata {
	pub name: &'static str,
	pub windows_id: Option<u16>,
	pub family: CodePageFamily,
}

impl CodePage {
	pub const fn metadata(self) -> CodePageMetadata {
		use CodePage::*;
		use CodePageFamily::{EastAsian, Oem, Windows};

		match self {
			Oem437 => meta("OEM United States", 437, Oem),
			Asmo708 => meta("ASMO 708", 708, Oem),
			Dos720 => meta("DOS Arabic", 720, Oem),
			Oem737 => meta("OEM Greek", 737, Oem),
			Oem775 => meta("OEM Baltic", 775, Oem),
			Oem850 => meta("OEM Multilingual Latin 1", 850, Oem),
			Oem852 => meta("OEM Latin 2", 852, Oem),
			Oem855 => meta("OEM Cyrillic", 855, Oem),
			Oem857 => meta("OEM Turkish", 857, Oem),
			Oem858 => meta("OEM Multilingual Latin 1 + Euro", 858, Oem),
			Oem860 => meta("OEM Portuguese", 860, Oem),
			Oem861 => meta("OEM Icelandic", 861, Oem),
			Oem862 => meta("OEM Hebrew", 862, Oem),
			Oem863 => meta("OEM French Canadian", 863, Oem),
			Oem864 => meta("OEM Arabic", 864, Oem),
			Oem865 => meta("OEM Nordic", 865, Oem),
			Oem866 => meta("OEM Russian", 866, Oem),
			Oem869 => meta("OEM Greek", 869, Oem),

			Windows874 => meta("Thai", 874, Windows),
			Windows1250 => meta("Central European", 1250, Windows),
			Windows1251 => meta("Cyrillic", 1251, Windows),
			Windows1252 => meta("Western European", 1252, Windows),
			Windows1253 => meta("Greek", 1253, Windows),
			Windows1254 => meta("Turkish", 1254, Windows),
			Windows1255 => meta("Hebrew", 1255, Windows),
			Windows1256 => meta("Arabic", 1256, Windows),
			Windows1257 => meta("Baltic", 1257, Windows),
			Windows1258 => meta("Vietnamese", 1258, Windows),
			// ShiftJis932 => meta("Shift JIS", 932, EastAsian),
			// Gbk936 => meta("GBK", 936, EastAsian),
			// Korean949 => meta("Korean", 949, EastAsian),
			// Big5_950 => meta("Big5", 950, EastAsian),
			// Johab1361 => meta("Johab", 1361, EastAsian),
		}
	}
}

const fn meta(name: &'static str, id: u16, family: CodePageFamily) -> CodePageMetadata {
	CodePageMetadata {
		name,
		windows_id: Some(id),
		family,
	}
}
