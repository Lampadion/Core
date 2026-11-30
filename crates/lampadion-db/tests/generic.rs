// SPDX-FileCopyrightText: © 2026 Yalla Nkardaz
// SPDX-License-Identifier: MPL-2.0

// Just a blank-test
#[cfg(test)]
pub(crate) mod db_tests {
	use proptest::{prelude::*, test_runner::FileFailurePersistence};

	prop_compose! {
		pub(crate) fn arb_dummy_input()(
			id in "[a-z_]{3,10}",
			multiplier in 1usize..5,
		) -> (String, usize) {
			(id, multiplier)
		}
	}

	pub fn generic_test_logic(id: &str, multiplier: usize) -> Vec<String> {
		(0..multiplier).map(|i| format!("{id}_{i}")).collect()
	}

	proptest! {
				#![proptest_config(ProptestConfig {
								failure_persistence: Some(Box::new(
												FileFailurePersistence::Direct("proptest-regressions")
								)),
								..ProptestConfig::default()
				})]

		#[test]
		fn generic_test((id, multiplier) in arb_dummy_input()) {
			let expanded = generic_test_logic(&id, multiplier);

			prop_assert_eq!(expanded.len(), multiplier);
		}
	}
}
