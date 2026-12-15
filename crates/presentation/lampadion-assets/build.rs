// SPDX-FileCopyrightText: © 2026 Yalla Nkardaz
// SPDX-License-Identifier: MPL-2.0

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::{env, fs};

use svg_to_icons::{
	create_icns, create_ico, create_png_512, create_pngs, create_web_targets, svg_to_icon_data,
};

fn main() {
	let out_dir = PathBuf::from(env::var("OUT_DIR").expect("OUT_DIR is not set"));
	let icons_root = Path::new("assets/graphics/icons");

	let is_debug = env::var("PROFILE").as_deref() == Ok("debug");
	let is_wasm = env::var("CARGO_CFG_TARGET_ARCH").as_deref() == Ok("wasm32");
	let should_watch_cargo = !(is_debug && !is_wasm);

	let target_dir = out_dir
		.ancestors()
		.find(|p| p.file_name().is_some_and(|n| n == "target"))
		.map(Path::to_path_buf)
		.unwrap_or_else(|| out_dir.clone());
	let bundle_out = target_dir.join("lampadion-icons");

	println!("cargo:bundle_dir={}", bundle_out.display());
	if should_watch_cargo {
		println!("cargo:rerun-if-changed={}", icons_root.display());
	}
	println!("cargo:rerun-if-env-changed=LAMPADION_GEN_ICONS");

	let is_release = env::var("PROFILE").as_deref() == Ok("release");
	let force_icons = env::var("LAMPADION_GEN_ICONS").is_ok();
	let should_gen_bundles = is_release || force_icons;

	let mut groups: BTreeMap<String, Vec<(String, String, String)>> = BTreeMap::new();

	collect_svgs(
		icons_root,
		icons_root,
		&out_dir,
		&bundle_out,
		should_gen_bundles,
		should_watch_cargo,
		&mut groups,
	);

	let mut code = String::new();

	for (enum_name, items) in &mut groups {
		items.sort_by(|a, b| a.0.cmp(&b.0));

		code.push_str(&format!(
			"#[derive(Clone, Copy, Debug, PartialEq, Eq)]\npub enum {enum_name} {{\n"
		));
		for (variant, _, _) in items.iter() {
			code.push_str(&format!("\t{variant},\n"));
		}
		code.push_str("}\n\n");

		code.push_str(&format!("impl {enum_name} {{\n"));
		code.push_str(&format!("\tpub const ALL: &'static [{enum_name}] = &[\n"));
		for (variant, _, _) in items.iter() {
			code.push_str(&format!("\t\tSelf::{variant},\n"));
		}
		code.push_str("\t];\n\n");

		code.push_str("\tpub const fn id(&self) -> &'static str {\n\t\tmatch self {\n");
		for (variant, id, _) in items.iter() {
			code.push_str(&format!("\t\t\tSelf::{variant} => {id:?},\n"));
		}
		code.push_str("\t\t}\n\t}\n\n");

		code.push_str("\tpub fn from_id(id: &str) -> Option<Self> {\n\t\tmatch id {\n");
		for (variant, id, _) in items.iter() {
			code.push_str(&format!("\t\t\t{id:?} => Some(Self::{variant}),\n"));
		}
		code.push_str("\t\t\t_ => None,\n\t\t}\n\t}\n\n");

		code.push_str("\tpub fn svg(&self) -> &'static str {\n\t\tmatch self {\n");
		for (variant, _, rel_unix) in items.iter() {
			code.push_str(&format!(
				"\t\t\tSelf::{variant} => crate::resolve_svg({rel_unix:?}, include_str!(concat!(env!(\"OUT_DIR\"), \"/icons/{rel_unix}\"))),\n"
			));
		}
		code.push_str("\t\t}\n\t}\n\n");

		code.push_str(
			"\tpub fn render(&self) -> dioxus::prelude::Element {\n\t\tdioxus::prelude::rsx! {\n\t\t\tspan { style: \"display: contents;\", dangerous_inner_html: self.svg() }\n\t\t}\n\t}\n",
		);
		code.push_str("}\n\n");

		code.push_str(&format!(
			"impl From<{enum_name}> for lampadion_model::application::gui::IconRef {{\n\tfn from(i: {enum_name}) -> Self {{\n\t\tlampadion_model::application::gui::IconRef::Builtin(i.id().into())\n\t}}\n}}\n\n"
		));
	}

	code.push_str("pub fn builtin_svg(id: &str) -> Option<&'static str> {\n\tmatch id {\n");
	for (enum_name, items) in &groups {
		for (variant, id, _) in items {
			code.push_str(&format!(
				"\t\t{id:?} => Some({enum_name}::{variant}.svg()),\n"
			));
		}
	}
	code.push_str("\t\t_ => None,\n\t}\n}\n");

	fs::write(out_dir.join("generated_icons.rs"), code).unwrap();
}

fn collect_svgs(
	dir: &Path,
	root: &Path,
	out_dir: &Path,
	bundle_out: &Path,
	should_gen_bundles: bool,
	should_watch_cargo: bool,
	groups: &mut BTreeMap<String, Vec<(String, String, String)>>,
) {
	if should_watch_cargo {
		println!("cargo:rerun-if-changed={}", dir.display());
	}

	let Ok(entries) = fs::read_dir(dir) else {
		return;
	};

	for entry in entries.flatten() {
		let path = entry.path();
		if path.is_dir() {
			collect_svgs(
				&path,
				root,
				out_dir,
				bundle_out,
				should_gen_bundles,
				should_watch_cargo,
				groups,
			);
			continue;
		}

		if !path.extension().is_some_and(|ext| ext == "svg") {
			continue;
		}

		if should_watch_cargo {
			println!("cargo:rerun-if-changed={}", path.display());
		}

		let raw =
			fs::read_to_string(&path).unwrap_or_else(|e| panic!("Failed to read SVG {:?}: {}", path, e));
		let minified = minify_svg(&raw);

		let rel = path.strip_prefix(root).unwrap();
		let dst = out_dir.join("icons").join(rel);
		if let Some(parent) = dst.parent() {
			fs::create_dir_all(parent).unwrap();
		}
		fs::write(&dst, &minified).unwrap();

		let rel_unix = rel.to_str().unwrap().replace('\\', "/");
		let parts: Vec<&str> = rel_unix.trim_end_matches(".svg").split('/').collect();

		let Some((&file_raw, folders)) = parts.split_last() else {
			continue;
		};

		if folders == ["application"] && should_gen_bundles {
			generate_icon_bundle(&raw, &bundle_out.join(file_raw));
		}

		let enum_name = if folders.is_empty() {
			"Misc".to_string()
		} else {
			folders
				.iter()
				.map(|f| to_pascal_case(f))
				.collect::<String>()
		};

		let variant_name = to_pascal_case(file_raw);

		let id = if folders.is_empty() {
			file_raw.to_lowercase()
		} else {
			let prefix = folders
				.iter()
				.map(|f| f.to_lowercase())
				.collect::<Vec<_>>()
				.join(".");
			format!("{prefix}.{}", file_raw.to_lowercase())
		};

		groups
			.entry(enum_name)
			.or_default()
			.push((variant_name, id, rel_unix));
	}
}

fn generate_icon_bundle(svg: &str, out: &PathBuf) {
	if out.exists() {
		fs::remove_dir_all(out).unwrap();
	}
	fs::create_dir_all(out).unwrap();

	let sizes = [
		(16, "is32"),
		(32, "il32"),
		(48, "ih32"),
		(64, "ih32"),
		(128, "it32"),
		(256, "ic08"),
		(512, "ic09"),
		(1024, "ic10"),
	];

	let entries = svg_to_icon_data(svg, &sizes)
		.unwrap_or_else(|e| panic!("Failed to rasterize SVG for bundle {:?}: {e}", out));

	create_ico(&entries, &out.join("icon.ico"))
		.unwrap_or_else(|e| panic!("Failed to create icon.ico in {:?}: {e}", out));
	create_icns(&entries, &out.join("icon.icns"))
		.unwrap_or_else(|e| panic!("Failed to create icon.icns in {:?}: {e}", out));
	create_pngs(&entries, &sizes, out)
		.unwrap_or_else(|e| panic!("Failed to create PNGs in {:?}: {e}", out));
	create_png_512(svg, &out.join("icon-512.png"))
		.unwrap_or_else(|e| panic!("Failed to create icon-512.png in {:?}: {e}", out));
	create_web_targets(svg, out)
		.unwrap_or_else(|e| panic!("Failed to create web targets in {:?}: {e}", out));
}

fn to_pascal_case(s: &str) -> String {
	s.split(['-', '_', '.'])
		.filter(|part| !part.is_empty())
		.map(|part| {
			let mut chars = part.chars();
			match chars.next() {
				Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
				None => String::new(),
			}
		})
		.collect()
}

fn minify_svg(input: &str) -> String {
	let mut s = input.to_string();

	while let Some(start) = s.find("<?") {
		if let Some(end) = s[start..].find("?>") {
			s.replace_range(start..start + end + 2, "");
		} else {
			break;
		}
	}
	while let Some(start) = s.find("<!DOCTYPE") {
		if let Some(end) = s[start..].find('>') {
			s.replace_range(start..start + end + 1, "");
		} else {
			break;
		}
	}
	while let Some(start) = s.find("<!--") {
		if let Some(end) = s[start..].find("-->") {
			s.replace_range(start..start + end + 3, "");
		} else {
			break;
		}
	}
	while let Some(start) = s.find("<metadata") {
		if let Some(end) = s[start..].find("</metadata>") {
			s.replace_range(start..start + end + 11, "");
		} else {
			break;
		}
	}

	let mut out = String::with_capacity(s.len());
	let mut in_tag = false;
	let mut in_quotes: Option<char> = None;
	let mut prev_space = false;

	for ch in s.chars() {
		if let Some(q) = in_quotes {
			if ch == q {
				in_quotes = None;
				out.push(ch);
			} else if ch.is_whitespace() {
				if !prev_space {
					out.push(' ');
					prev_space = true;
				}
			} else {
				out.push(ch);
				prev_space = false;
			}
			continue;
		}

		match ch {
			'<' => {
				in_tag = true;
				prev_space = false;
				out.push('<');
			}
			'>' => {
				in_tag = false;
				prev_space = false;
				out.push('>');
			}
			'"' | '\'' if in_tag => {
				in_quotes = Some(ch);
				prev_space = false;
				out.push(ch);
			}
			c if c.is_whitespace() => {
				if in_tag && !prev_space && !out.ends_with('<') {
					out.push(' ');
					prev_space = true;
				}
			}
			c => {
				out.push(c);
				prev_space = false;
			}
		}
	}

	out.trim().to_string()
}
