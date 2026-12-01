// SPDX-FileCopyrightText: © 2026 Yalla Nkardaz
// SPDX-License-Identifier: MPL-2.0

use std::sync::RwLock;
use std::sync::atomic::{AtomicU64, Ordering};

use crate::revision::Revision;

pub struct HotCell<T, F> {
	cached_rev: AtomicU64,
	value: RwLock<Option<T>>,
	loader: F,
}

impl<T, F> HotCell<T, F> {
	#[inline]
	pub const fn new(loader: F) -> Self {
		Self {
			cached_rev: AtomicU64::new(0),
			value: RwLock::new(None),
			loader,
		}
	}
}

impl<T: Copy, F: Fn() -> T> HotCell<T, F> {
	pub fn get_copied(&self, revision: &Revision) -> T {
		let current = revision.current();

		if self.cached_rev.load(Ordering::Acquire) == current
			&& let Some(val) = *self.value.read().unwrap()
		{
			return val;
		}

		let fresh = (self.loader)();
		*self.value.write().unwrap() = Some(fresh);
		self.cached_rev.store(current, Ordering::Release);
		fresh
	}
}

impl<T: Clone, F: Fn() -> T> HotCell<T, F> {
	pub fn get_cloned(&self, revision: &Revision) -> T {
		let current = revision.current();

		if self.cached_rev.load(Ordering::Acquire) == current
			&& let Some(val) = self.value.read().unwrap().as_ref()
		{
			return val.clone();
		}

		let fresh = (self.loader)();
		*self.value.write().unwrap() = Some(fresh.clone());
		self.cached_rev.store(current, Ordering::Release);
		fresh
	}
}
