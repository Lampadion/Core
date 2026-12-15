// SPDX-FileCopyrightText: © 2026 Yalla Nkardaz
// SPDX-License-Identifier: MPL-2.0

scss!(UI_MAIN, "desktop/windows/main/main");
scss!(UI_INPUT_HINT, "desktop/windows/input_hint/input_hint");
scss!(UI_MODE_PICKER, "desktop/windows/mode_picker/mode_picker");

#[cfg(feature = "desktop")]
scss!(WINDOW_MAIN, "desktop/windows/main/window");
#[cfg(feature = "desktop")]
scss!(WINDOW_INPUT_HINT, "desktop/windows/input_hint/window");
#[cfg(feature = "desktop")]
scss!(WINDOW_MODE_PICKER, "desktop/windows/mode_picker/window");
