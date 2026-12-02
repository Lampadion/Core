//! `cargo xtask web-dev` и `web-dist`: разработка и сборка веб-сайта.
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;
use std::{fs, thread};

use lampadion_hot_reload::{DirWatcher, FileFilter};

use crate::util::{Res, dx, workspace_root};

const WEB_APP_DIR: &str = "apps/lampadion-website";
const WEB_PACKAGE: &str = "lampadion-website";
const WEB_PROFILE: &str = "web-release";
const WEB_PUBLIC_DIR: &str = "target/dx/lampadion-website/release/web/public";

const STYLES_SRC_DIR: &str = "crates/lampadion-styles/styles";
const DEV_STYLES_OUT_DIR: &str = "apps/lampadion-website/public/dev-styles";

const LOCALES_SRC_DIR: &str = "crates/lampadion-l10n/locale";
const DEV_LOCALES_OUT_DIR: &str = "apps/lampadion-website/public/dev-locales";

const DATA_WEB_SRC_DIR: &str = "crates/lampadion-data/data/website";
const DEV_DATA_OUT_DIR: &str = "apps/lampadion-website/public/dev-data";

const ICONS_SRC_DIR: &str = "crates/lampadion-assets/assets/graphics/icons";
const DEV_ICONS_OUT_DIR: &str = "apps/lampadion-website/public/dev-icons";

// Конфиг и шаблон лежат в самом крейте сайта.
const ABOUT_CONFIG: &str = "apps/lampadion-website/about.toml";
const ABOUT_TEMPLATE: &str = "about.hbs";
const ABOUT_MANIFEST: &str = "apps/lampadion-website/Cargo.toml";
const LICENSES_FILE: &str = "licenses.html";

pub fn help() -> String {
	"cargo xtask web-dev [аргументы dx]\n\
     \n\
     Запускает `dx serve --web` для apps/lampadion-website с live-обновлением SCSS, FTL и RON (website).\n\
     \n\
     cargo xtask web-dist [аргументы dx]\n\
     \n\
     Собирает статическую версию сайта (`dx bundle --web`, профиль web-release).\n\
     Дополнительные аргументы передаются в dx как есть."
		.into()
}

/// Запускает Dioxus CLI для разработки Website.
pub fn dev(args: impl Iterator<Item = String>) -> Res<()> {
	let root = workspace_root()?;

	let styles_src = root.join(STYLES_SRC_DIR);
	let dev_styles_out = root.join(DEV_STYLES_OUT_DIR);

	let locales_src = root.join(LOCALES_SRC_DIR);
	let dev_locales_out = root.join(DEV_LOCALES_OUT_DIR);

	let data_src = root.join(DATA_WEB_SRC_DIR);
	let dev_data_out = root.join(DEV_DATA_OUT_DIR);

	let icons_src = root.join(ICONS_SRC_DIR);
	let dev_icons_out = root.join(DEV_ICONS_OUT_DIR);

	// Первичная подготовка ресурсов до старта dx serve
	compile_all_scss(&styles_src, &styles_src, &dev_styles_out);
	sync_all_locales(&locales_src, &dev_locales_out);
	sync_flat_dir(&data_src, &dev_data_out, "ron");
	sync_flat_dir(&icons_src, &dev_icons_out, "svg");

	// Фоновый наблюдатель за SCSS, FTL и website RON для мгновенного обновления в браузере
	thread::spawn(move || {
		let styles_watcher = DirWatcher::new(&styles_src, FileFilter::by_extensions(&["scss"]));
		let locales_watcher = DirWatcher::new(&locales_src, FileFilter::by_extensions(&["ftl"]));
		let data_watcher = DirWatcher::new(&data_src, FileFilter::by_extensions(&["ron"]));
		let icons_watcher = DirWatcher::new(&icons_src, FileFilter::by_extensions(&["svg"]));

		let mut last_styles_rev = styles_watcher.current_revision();
		let mut last_locales_rev = locales_watcher.current_revision();
		let mut last_data_rev = data_watcher.current_revision();
		let mut last_icons_rev = icons_watcher.current_revision();

		loop {
			thread::sleep(Duration::from_millis(100));

			let styles_rev = styles_watcher.current_revision();
			if styles_rev != last_styles_rev {
				last_styles_rev = styles_rev;
				compile_all_scss(&styles_src, &styles_src, &dev_styles_out);
			}

			let locales_rev = locales_watcher.current_revision();
			if locales_rev != last_locales_rev {
				last_locales_rev = locales_rev;
				sync_all_locales(&locales_src, &dev_locales_out);
			}

			let data_rev = data_watcher.current_revision();
			if data_rev != last_data_rev {
				last_data_rev = data_rev;
				sync_flat_dir(&data_src, &dev_data_out, "ron");
			}

			let icons_rev = icons_watcher.current_revision();
			if icons_rev != last_icons_rev {
				last_icons_rev = icons_rev;
				sync_flat_dir(&icons_src, &dev_icons_out, "svg");
			}
		}
	});

	let app_dir = root.join(WEB_APP_DIR);
	dx(&app_dir, &["serve", "--web", "--package", WEB_PACKAGE], args)
}

/// Собирает статическую версию Website.
pub fn dist(args: impl Iterator<Item = String>) -> Res<()> {
	let root = workspace_root()?;

	// Удаляем временные dev-ресурсы, если они остались от web-dev
	for temp_dir in [DEV_STYLES_OUT_DIR, DEV_LOCALES_OUT_DIR, DEV_DATA_OUT_DIR, DEV_ICONS_OUT_DIR] {
		let path = root.join(temp_dir);
		if path.exists() {
			fs::remove_dir_all(&path)?;
		}
	}

	// Имена wasm и js содержат хэш содержимого, поэтому без очистки
	// старые версии остаются рядом с новыми.
	let public = root.join(WEB_PUBLIC_DIR);
	if public.exists() {
		fs::remove_dir_all(&public)?;
	}

	let app_dir = root.join(WEB_APP_DIR);
	dx(
		&app_dir,
		&["bundle", "--web", "--package", WEB_PACKAGE, "--profile", WEB_PROFILE],
		args,
	)?;

	generate_licenses()
}

fn compile_all_scss(dir: &Path, root: &Path, out_root: &Path) {
	let options = grass::Options::default().style(grass::OutputStyle::Expanded).load_path(root);

	compile_dir_recursive(dir, root, out_root, &options);
}

fn compile_dir_recursive(dir: &Path, root: &Path, out_root: &Path, options: &grass::Options) {
	let Ok(entries) = fs::read_dir(dir) else {
		return;
	};

	for entry in entries.flatten() {
		let path = entry.path();
		if path.is_dir() {
			compile_dir_recursive(&path, root, out_root, options);
			continue;
		}

		let is_scss = path.extension().is_some_and(|ext| ext == "scss");
		let is_partial = path.file_name().and_then(|n| n.to_str()).is_some_and(|n| n.starts_with('_'));

		if !is_scss || is_partial {
			continue;
		}

		let css = match grass::from_path(&path, options) {
			Ok(c) => c,
			Err(e) => {
				eprintln!("[scss] Ошибка компиляции {:?}:\n{}", path, e);
				format!("/* SCSS ERROR in {}: {} */", path.display(), e)
			}
		};

		let Ok(rel_path) = path.strip_prefix(root) else {
			continue;
		};
		let dst: PathBuf = out_root.join(rel_path).with_extension("css");

		if let Some(parent) = dst.parent() {
			let _ = fs::create_dir_all(parent);
		}
		let _ = fs::write(&dst, css);
	}
}

fn sync_all_locales(root: &Path, out_root: &Path) {
	let mut map: BTreeMap<String, Vec<String>> = BTreeMap::new();

	if let Ok(entries) = fs::read_dir(root) {
		for entry in entries.flatten() {
			let path = entry.path();
			let Some(name) = path.file_name().and_then(|n| n.to_str()) else {
				continue;
			};

			if path.is_file() && path.extension().is_some_and(|ext| ext == "ftl") {
				let lang_id = path.file_stem().unwrap().to_str().unwrap().to_string();
				copy_rel(&path, root, out_root);
				map.entry(lang_id).or_default().push(name.to_string());
			} else if path.is_dir() {
				let lang_id = name.to_string();
				collect_by_ext(&path, root, out_root, "ftl", map.entry(lang_id).or_default());
			}
		}
	}

	for files in map.values_mut() {
		files.sort();
	}

	let mut index = String::new();
	for (lang_id, files) in &map {
		for rel in files {
			let unix_rel = rel.replace('\\', "/");
			index.push_str(lang_id);
			index.push('\t');
			index.push_str(&unix_rel);
			index.push('\n');
		}
	}

	let _ = fs::create_dir_all(out_root);
	let _ = fs::write(out_root.join("index.tsv"), index);
}

fn sync_flat_dir(root: &Path, out_root: &Path, ext: &str) {
	let mut files = Vec::new();
	collect_by_ext(root, root, out_root, ext, &mut files);
	files.sort();

	let mut index = String::new();
	for rel in &files {
		index.push_str(&rel.replace('\\', "/"));
		index.push('\n');
	}

	let _ = fs::create_dir_all(out_root);
	let _ = fs::write(out_root.join("index.tsv"), index);
}

fn collect_by_ext(dir: &Path, root: &Path, out_root: &Path, target_ext: &str, out_list: &mut Vec<String>) {
	let Ok(entries) = fs::read_dir(dir) else {
		return;
	};

	for entry in entries.flatten() {
		let path = entry.path();
		if path.is_dir() {
			collect_by_ext(&path, root, out_root, target_ext, out_list);
			continue;
		}

		if path.extension().is_some_and(|ext| ext == target_ext) {
			copy_rel(&path, root, out_root);
			if let Ok(rel) = path.strip_prefix(root)
				&& let Some(rel_str) = rel.to_str()
			{
				out_list.push(rel_str.to_string());
			}
		}
	}
}

fn copy_rel(src: &Path, root: &Path, out_root: &Path) {
	let Ok(rel) = src.strip_prefix(root) else {
		return;
	};
	let dst = out_root.join(rel);
	if let Some(parent) = dst.parent() {
		let _ = fs::create_dir_all(parent);
	}
	let _ = fs::copy(src, dst);
}

/// Генерирует страницу со сторонними лицензиями прямо в dist сайта.
fn generate_licenses() -> Res<()> {
	let root = workspace_root()?;
	let public = root.join(WEB_PUBLIC_DIR);

	// dx мог положить результат в другое место или не создать public.
	if !public.is_dir() {
		return Err(format!("нет каталога {}: dx bundle не создал dist", public.display()).into());
	}

	let out = public.join(LICENSES_FILE);
	let status = Command::new("cargo")
		.current_dir(&root)
		.args(["about", "generate"])
		.args(["--manifest-path", ABOUT_MANIFEST])
		.args(["--config", ABOUT_CONFIG])
		.arg("--output-file")
		.arg(&out)
		.arg(ABOUT_TEMPLATE)
		.status()
		.map_err(|e| format!("не удалось запустить cargo-about (cargo install cargo-about): {e}"))?;

	if !status.success() {
		return Err(format!("cargo about завершился с кодом {status}").into());
	}

	println!("Лицензии записаны в {}", out.display());
	Ok(())
}
