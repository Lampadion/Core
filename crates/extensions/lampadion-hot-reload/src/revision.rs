// SPDX-FileCopyrightText: © 2026 Yalla Nkardaz
// SPDX-License-Identifier: MPL-2.0

use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

#[derive(Debug, Clone)]
pub struct Revision {
	counter: Arc<AtomicU64>,
}

impl Default for Revision {
	fn default() -> Self {
		Self::new()
	}
}

impl Revision {
	#[inline]
	pub fn new() -> Self {
		Self {
			counter: Arc::new(AtomicU64::new(1)),
		}
	}

	#[inline]
	pub fn current(&self) -> u64 {
		self.counter.load(Ordering::Acquire)
	}

	#[inline]
	pub fn bump(&self) -> u64 {
		self.counter.fetch_add(1, Ordering::Release) + 1
	}
}
