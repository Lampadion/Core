use dioxus::desktop::{Config, LogicalSize, WindowBuilder};

#[cfg(target_os = "windows")]
use dioxus::desktop::tao::platform::windows::WindowBuilderExtWindows;

pub fn frameless(title: &str, size: LogicalSize<f64>) -> WindowBuilder {
	let mut window = WindowBuilder::new()
		.with_decorations(false)
		.with_transparent(true)
		.with_title(title)
		.with_inner_size(size);

	#[cfg(target_os = "windows")]
	{
		window = window.with_undecorated_shadow(false);
	}

	window
}

fn index_html(root_id: &str) -> String {
	format!(
		r#"<!DOCTYPE html>
<html>
	<head>
		<meta charset="UTF-8">

		<meta name="viewport" content="width=device-width, initial-scale=1.0, viewport-fit=cover">

		<meta name="referrer" content="strict-origin-when-cross-origin">

		<meta name="format-detection" content="telephone=no">

		<meta name="color-scheme" content="light dark">

		<meta name="author" content="Yalla Nkardaz">

		<meta name="application-name" content="Lampadion">

		<meta name="generator" content="Dioxus">

		<link rel="preconnect" href="https://fonts.googleapis.com">
		<link rel="preconnect" href="https://fonts.gstatic.com" crossorigin>
	</head>

	<body>
		<div id="{root_id}"></div>
	</body>
</html>"#
	)
}

pub fn base_config(root_id: &str, window: WindowBuilder) -> Config {
	Config::new()
		.with_menu(None)
		.with_background_color((0, 0, 0, 0))
		.with_custom_index(index_html(root_id))
		.with_root_name(root_id)
		.with_window(window)
}
