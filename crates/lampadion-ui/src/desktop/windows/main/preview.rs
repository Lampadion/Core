// SPDX-FileCopyrightText: © 2026 Yalla Nkardaz
// SPDX-License-Identifier: MPL-2.0

use dioxus::prelude::*;

use super::{DesktopApplicationLayout, MainWindowActions, use_window_context};
use crate::desktop::shared::controls::WindowControls;
use crate::shared::ScopedStyle;
use lampadion_styles::desktop::UI_MAIN;

#[derive(Props, Clone, PartialEq)]
pub struct DesktopApplicationPreviewProps {
	#[props(default = MainWindowActions::noop())]
	pub actions: MainWindowActions,
}

#[component]
pub fn DesktopApplicationPreview(props: DesktopApplicationPreviewProps) -> Element {
	use_context_provider(WindowControls::noop);
	use_context_provider(|| props.actions);
	use_window_context();

	rsx! {
					ScopedStyle { sheet: &UI_MAIN }

					article {
									class: "desktop-application-preview desktop-application-preview--main-window",
									"aria-label": "Предпросмотр окна Lampadion",
									DesktopApplicationLayout {}
					}
	}
}
