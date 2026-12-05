// SPDX-FileCopyrightText: © 2026 Yalla Nkardaz
// SPDX-License-Identifier: MPL-2.0

use std::collections::{BTreeMap, BTreeSet};

#[derive(Default)]
struct Node {
	children: BTreeMap<String, Node>,
	is_dir: bool,
}

pub fn render(files: &BTreeSet<String>, out: &mut String) {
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
	walk(&root, "", out);
}

fn walk(node: &Node, prefix: &str, out: &mut String) {
	let total = node.children.len();
	for (i, (name, child)) in node.children.iter().enumerate() {
		let is_last = i + 1 == total;
		out.push_str(prefix);
		out.push_str(if is_last { "└── " } else { "├── " });
		out.push_str(name);
		if child.is_dir {
			out.push('/');
		}
		out.push('\n');
		if child.is_dir {
			let next = format!("{prefix}{}", if is_last { "    " } else { "│   " });
			walk(child, &next, out);
		}
	}
}
