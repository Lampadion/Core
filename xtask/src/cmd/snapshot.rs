//! `cargo xtask snapshot`: снимок дерева workspace в один файл.

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

use crate::util::{Res, workspace_root};

const OUT_FILE: &str = "workspace-snapshot.txt";

pub fn help() -> String {
	"cargo xtask snapshot\n\
     \n\
     Записывает в корень репозитория файл workspace-snapshot.txt в формате:\n\
     \n\
     YYYY/MM/DD\n\
     <tree>\n\
     \n\
     Состав файлов берётся из git: учитываются отслеживаемые и неигнорируемые\n\
     файлы (как `git ls-files` + `git ls-files --others --exclude-standard`).\n\
     Всё, что покрыто .gitignore (включая target/), в снимок не попадает."
		.into()
}

pub fn run(_args: impl Iterator<Item = String>) -> Res<()> {
	let root = workspace_root()?;
	let date = today()?;
	let files = git_visible_files(&root)?;

	let mut out = String::new();
	out.push_str(&date);
	out.push('\n');
	render_tree(&files, &mut out);

	let path = root.join(OUT_FILE);
	fs::write(&path, out)?;
	println!("Готово: {}", path.display());
	Ok(())
}

/// Пути (с `/`), которые git считает частью проекта:
/// отслеживаемые + неигнорируемые неотслеживаемые.
fn git_visible_files(root: &Path) -> Res<BTreeSet<String>> {
	let tracked = git_ls_files(root, &["ls-files", "-z"])?;
	let untracked = git_ls_files(root, &["ls-files", "-z", "--others", "--exclude-standard"])?;
	Ok(tracked.into_iter().chain(untracked).collect())
}

fn git_ls_files(root: &Path, args: &[&str]) -> Res<Vec<String>> {
	let out = std::process::Command::new("git")
		.current_dir(root)
		.args(args)
		.output()
		.map_err(|e| format!("не удалось запустить `git` (установлен и есть в PATH?): {e}"))?;
	if !out.status.success() {
		return Err(format!("`git {}` завершился с ошибкой", args.join(" ")).into());
	}
	// `-z` => разделитель NUL; так безопасно для имён с пробелами/юникодом.
	Ok(
		out
			.stdout
			.split(|b| *b == 0)
			.filter(|s| !s.is_empty())
			.map(|s| String::from_utf8_lossy(s).into_owned())
			.collect(),
	)
}

/// Собирает дерево из плоского списка путей вида `a/b/c`.
fn render_tree(files: &BTreeSet<String>, out: &mut String) {
	// Узел дерева: имя + дети (BTreeMap даёт детерминированный порядок).
	#[derive(Default)]
	struct Node {
		children: std::collections::BTreeMap<String, Node>,
		is_dir: bool,
	}

	let mut root = Node::default();
	for path in files {
		let mut cur = &mut root;
		let parts: Vec<&str> = path.split('/').collect();
		let last = parts.len().saturating_sub(1);
		for (i, part) in parts.iter().enumerate() {
			let child = cur.children.entry((*part).to_string()).or_default();
			if i < last {
				child.is_dir = true;
			}
			cur = child;
		}
	}

	fn walk(node: &Node, prefix: &str, out: &mut String) {
		let total = node.children.len();
		for (i, (name, child)) in node.children.iter().enumerate() {
			let is_last = i + 1 == total;
			let branch = if is_last { "└── " } else { "├── " };
			out.push_str(prefix);
			out.push_str(branch);
			out.push_str(name);
			if child.is_dir {
				out.push('/');
			}
			out.push('\n');

			if child.is_dir {
				let next_prefix = format!("{prefix}{}", if is_last { "    " } else { "│   " });
				walk(child, &next_prefix, out);
			}
		}
	}

	walk(&root, "", out);
}

/// Дата в формате `YYYY/MM/DD` без внешних зависимостей (UTC).
fn today() -> Res<String> {
	use std::time::{SystemTime, UNIX_EPOCH};
	let secs = SystemTime::now()
		.duration_since(UNIX_EPOCH)
		.map_err(|e| format!("системные часы ушли в прошлое: {e}"))?
		.as_secs() as i64;

	let (y, m, d) = civil_from_days(secs.div_euclid(86_400));
	Ok(format!("{y:04}/{m:02}/{d:02}"))
}

/// Дни от эпохи → (год, месяц, день). Алгоритм Говарда Хиннанта.
fn civil_from_days(z: i64) -> (i64, u32, u32) {
	let z = z + 719_468;
	let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
	let doe = (z - era * 146_097) as u64;
	let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
	let y = yoe as i64 + era * 400;
	let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
	let mp = (5 * doy + 2) / 153;
	let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
	let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
	(if m <= 2 { y + 1 } else { y }, m, d)
}
