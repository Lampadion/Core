//! Справка: собирается из описаний, которые лежат рядом с каждой командой.

use crate::cmd::{dist, gui, web, web_git};

pub fn print() {
	let parts = [dist::help(), gui::help(), web::help(), web_git::help()];
	println!("{}", parts.join("\n\n"));
}
