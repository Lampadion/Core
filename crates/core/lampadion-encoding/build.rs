// SPDX-FileCopyrightText: © 2026 Yalla Nkardaz
// SPDX-License-Identifier: MPL-2.0

use std::{
	collections::BTreeMap,
	env, fs,
	io::Write,
	path::{Path, PathBuf},
	process::Command,
};

const CODE_PAGES: &[(&str, &str, &str)] = &[
	// OEM / DOS
	(
		"CP437",
		"https://www.unicode.org/Public/MAPPINGS/VENDORS/MICSFT/PC/CP437.TXT",
		"Oem437",
	),
	(
		"CP737",
		"https://www.unicode.org/Public/MAPPINGS/VENDORS/MICSFT/PC/CP737.TXT",
		"Oem737",
	),
	(
		"CP775",
		"https://www.unicode.org/Public/MAPPINGS/VENDORS/MICSFT/PC/CP775.TXT",
		"Oem775",
	),
	(
		"CP850",
		"https://www.unicode.org/Public/MAPPINGS/VENDORS/MICSFT/PC/CP850.TXT",
		"Oem850",
	),
	(
		"CP852",
		"https://www.unicode.org/Public/MAPPINGS/VENDORS/MICSFT/PC/CP852.TXT",
		"Oem852",
	),
	(
		"CP855",
		"https://www.unicode.org/Public/MAPPINGS/VENDORS/MICSFT/PC/CP855.TXT",
		"Oem855",
	),
	(
		"CP857",
		"https://www.unicode.org/Public/MAPPINGS/VENDORS/MICSFT/PC/CP857.TXT",
		"Oem857",
	),
	(
		"CP860",
		"https://www.unicode.org/Public/MAPPINGS/VENDORS/MICSFT/PC/CP860.TXT",
		"Oem860",
	),
	(
		"CP861",
		"https://www.unicode.org/Public/MAPPINGS/VENDORS/MICSFT/PC/CP861.TXT",
		"Oem861",
	),
	(
		"CP862",
		"https://www.unicode.org/Public/MAPPINGS/VENDORS/MICSFT/PC/CP862.TXT",
		"Oem862",
	),
	(
		"CP863",
		"https://www.unicode.org/Public/MAPPINGS/VENDORS/MICSFT/PC/CP863.TXT",
		"Oem863",
	),
	(
		"CP864",
		"https://www.unicode.org/Public/MAPPINGS/VENDORS/MICSFT/PC/CP864.TXT",
		"Oem864",
	),
	(
		"CP865",
		"https://www.unicode.org/Public/MAPPINGS/VENDORS/MICSFT/PC/CP865.TXT",
		"Oem865",
	),
	(
		"CP866",
		"https://www.unicode.org/Public/MAPPINGS/VENDORS/MICSFT/PC/CP866.TXT",
		"Oem866",
	),
	(
		"CP869",
		"https://www.unicode.org/Public/MAPPINGS/VENDORS/MICSFT/PC/CP869.TXT",
		"Oem869",
	),
	// Windows ANSI
	(
		"CP874",
		"https://www.unicode.org/Public/MAPPINGS/VENDORS/MICSFT/WINDOWS/CP874.TXT",
		"Windows874",
	),
	(
		"CP1250",
		"https://www.unicode.org/Public/MAPPINGS/VENDORS/MICSFT/WINDOWS/CP1250.TXT",
		"Windows1250",
	),
	(
		"CP1251",
		"https://www.unicode.org/Public/MAPPINGS/VENDORS/MICSFT/WINDOWS/CP1251.TXT",
		"Windows1251",
	),
	(
		"CP1252",
		"https://www.unicode.org/Public/MAPPINGS/VENDORS/MICSFT/WINDOWS/CP1252.TXT",
		"Windows1252",
	),
	(
		"CP1253",
		"https://www.unicode.org/Public/MAPPINGS/VENDORS/MICSFT/WINDOWS/CP1253.TXT",
		"Windows1253",
	),
	(
		"CP1254",
		"https://www.unicode.org/Public/MAPPINGS/VENDORS/MICSFT/WINDOWS/CP1254.TXT",
		"Windows1254",
	),
	(
		"CP1255",
		"https://www.unicode.org/Public/MAPPINGS/VENDORS/MICSFT/WINDOWS/CP1255.TXT",
		"Windows1255",
	),
	(
		"CP1256",
		"https://www.unicode.org/Public/MAPPINGS/VENDORS/MICSFT/WINDOWS/CP1256.TXT",
		"Windows1256",
	),
	(
		"CP1257",
		"https://www.unicode.org/Public/MAPPINGS/VENDORS/MICSFT/WINDOWS/CP1257.TXT",
		"Windows1257",
	),
	(
		"CP1258",
		"https://www.unicode.org/Public/MAPPINGS/VENDORS/MICSFT/WINDOWS/CP1258.TXT",
		"Windows1258",
	),
	// East Asian
	(
		"CP932",
		"https://www.unicode.org/Public/MAPPINGS/VENDORS/MICSFT/WINDOWS/CP932.TXT",
		"ShiftJis932",
	),
	(
		"CP936",
		"https://www.unicode.org/Public/MAPPINGS/VENDORS/MICSFT/WINDOWS/CP936.TXT",
		"Gbk936",
	),
	(
		"CP949",
		"https://www.unicode.org/Public/MAPPINGS/VENDORS/MICSFT/WINDOWS/CP949.TXT",
		"Korean949",
	),
	(
		"CP950",
		"https://www.unicode.org/Public/MAPPINGS/VENDORS/MICSFT/WINDOWS/CP950.TXT",
		"Big5_950",
	),
];

fn main() {
	println!("cargo:rerun-if-changed=build.rs");

	let manifest_dir =
		PathBuf::from(env::var("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR not set"));
	let dest = manifest_dir.join("src").join("code_page").join("tables.rs");
	let mut f = fs::File::create(&dest).expect("failed to create tables.rs");
}
