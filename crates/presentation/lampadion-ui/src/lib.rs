// SPDX-FileCopyrightText: © 2026 Yalla Nkardaz
// SPDX-License-Identifier: MPL-2.0

#[cfg(any(feature = "desktop", feature = "propylaion"))]
pub mod desktop;

pub mod shared;

#[cfg(feature = "web")]
pub mod web;

#[cfg(test)]
mod tests {
	use lampadion_env::appearance::{system_scheme, system_scheme_or_default};

	#[test]
	fn tmode() {
		match system_scheme() {
			Ok(scheme) => println!("system_scheme(): {scheme:?}"),
			Err(err) => {
				println!("system_scheme() failed: {err:?}; using fallback");
				let fallback = system_scheme_or_default();
				println!("system_scheme_or_default(): {fallback:?}");
			}
		}
	}
}
