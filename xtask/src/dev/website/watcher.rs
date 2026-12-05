// SPDX-FileCopyrightText: © 2026 Yalla Nkardaz
// SPDX-License-Identifier: MPL-2.0

use std::thread;
use std::time::Duration;

use lampadion_hot_reload::{DirWatcher, FileFilter};

use super::paths::DevPaths;
use super::{locales, resources, scss};

pub fn spawn(paths: DevPaths) {
	thread::spawn(move || run(paths));
}

fn run(paths: DevPaths) {
	let styles_watcher = DirWatcher::new(&paths.styles_src, FileFilter::by_extensions(&["scss"]));
	let locales_watcher = DirWatcher::new(&paths.locales_src, FileFilter::by_extensions(&["ftl"]));
	let data_watcher = DirWatcher::new(&paths.data_src, FileFilter::by_extensions(&["ron"]));
	let icons_watcher = DirWatcher::new(&paths.icons_src, FileFilter::by_extensions(&["svg"]));

	let mut last_styles_rev = styles_watcher.current_revision();
	let mut last_locales_rev = locales_watcher.current_revision();
	let mut last_data_rev = data_watcher.current_revision();
	let mut last_icons_rev = icons_watcher.current_revision();

	loop {
		thread::sleep(Duration::from_millis(100));

		let styles_rev = styles_watcher.current_revision();
		if styles_rev != last_styles_rev {
			eprintln!("[watcher] scss changed");
			last_styles_rev = styles_rev;
			scss::compile_all(&paths);
		}

		let locales_rev = locales_watcher.current_revision();
		if locales_rev != last_locales_rev {
			eprintln!("[watcher] ftl changed");
			last_locales_rev = locales_rev;
			locales::sync_all(&paths);
		}

		let data_rev = data_watcher.current_revision();
		if data_rev != last_data_rev {
			eprintln!("[watcher] ron changed");
			last_data_rev = data_rev;
			resources::sync_flat(&paths.data_src, &paths.dev_data_out, "ron");
		}

		let icons_rev = icons_watcher.current_revision();
		if icons_rev != last_icons_rev {
			eprintln!("[watcher] assets changed");
			last_icons_rev = icons_rev;
			resources::sync_flat(&paths.icons_src, &paths.dev_icons_out, "svg");
		}
	}
}
