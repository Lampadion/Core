// SPDX-FileCopyrightText: © 2026 Yalla Nkardaz
// SPDX-License-Identifier: MPL-2.0

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum CodePage {
	// OEM / DOS
	Oem437,  // OEM United States (Latin US)
	Asmo708, // ASMO 708 (Arabic)
	Dos720,  // DOS Arabic
	Oem737,  // OEM Greek
	Oem775,  // OEM Baltic
	Oem850,  // OEM Multilingual Latin I
	Oem852,  // OEM Latin II (Central and Eastern European)
	Oem855,  // OEM Cyrillic
	Oem857,  // OEM Turkish
	Oem858,  // OEM Multilingual Latin I with Euro sign
	Oem860,  // OEM Portuguese
	Oem861,  // OEM Icelandic
	Oem862,  // OEM Hebrew
	Oem863,  // OEM French Canadian
	Oem864,  // OEM Arabic
	Oem865,  // OEM Nordic
	Oem866,  // OEM Russian (Cyrillic)
	Oem869,  // OEM Greek (Modern Greek)

	// Windows ANSI
	Windows874,  // Windows Thai
	Windows1250, // Windows Central European
	Windows1251, // Windows Cyrillic
	Windows1252, // Windows Western European (Latin I)
	Windows1253, // Windows Greek
	Windows1254, // Windows Turkish
	Windows1255, // Windows Hebrew
	Windows1256, // Windows Arabic
	Windows1257, // Windows Baltic
	Windows1258, // Windows Vietnamese

	             // East Asian
	             // ShiftJis932, // Shift JIS (Japanese)
	             // Gbk936,      // GBK (Simplified Chinese)
	             // Korean949,   // Unified Hangul Code (Korean)
	             // Big5_950,    // Big5 (Traditional Chinese)
	             // Johab1361,   // Johab (Korean)
}
