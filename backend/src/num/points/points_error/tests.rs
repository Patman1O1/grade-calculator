// ── Aliases ──────────────────────────────────────────────────────────────────
use super::PointsError;

// ── Constants ────────────────────────────────────────────────────────────────
/// Every `PointsError` variant.
const VARIANTS: [PointsError; 2] = [
	PointsError::NegativeError,
	PointsError::NonFiniteError
];

// ── Representation Tests ─────────────────────────────────────────────────────
mod repr {
	// ── Aliases ──────────────────────────────────────────────────────────────
	use super::PointsError;
	use core::mem;

	// ── Tests ────────────────────────────────────────────────────────────────
	#[test]
	fn one_byte() {
		assert_eq!(mem::size_of::<PointsError>(), 1);
	}

	#[test]
	fn option_is_one_byte() {
		assert_eq!(mem::size_of::<Option<PointsError>>(), 1);
	}

	#[test]
	fn discriminants() {
		assert_eq!(PointsError::NegativeError as u8, 0);
		assert_eq!(PointsError::NonFiniteError as u8, 1);
	}
}

// ── Trait Tests ──────────────────────────────────────────────────────────────
mod traits {
	// ── `Clone for PointsError` Tests ────────────────────────────────────────
	mod clone {
		// ── Aliases ──────────────────────────────────────────────────────────
		use super::super::VARIANTS;

		// ── Tests ────────────────────────────────────────────────────────────
		#[test]
		fn preserves_variant() {
			for err in VARIANTS {
				assert_eq!(Clone::clone(&err), err);
			}
		}
	}

	// ── `Copy for PointsError` Tests ─────────────────────────────────────────
	mod copy {
		// ── Aliases ──────────────────────────────────────────────────────────
		use super::super::{PointsError, VARIANTS};

		// ── Functions ────────────────────────────────────────────────────────
		const fn assert_copy<T: Copy>() {}

		// ── Tests ────────────────────────────────────────────────────────────
		#[test]
		fn implements_copy() { assert_copy::<PointsError>(); }

		#[test]
		fn usable_after_move() {
			for err in VARIANTS {
				let moved = err;

				assert_eq!(err, moved);
			}
		}
	}

	// ── `Eq for PointsError` Tests ───────────────────────────────────────────
	mod eq {
		// ── Aliases ──────────────────────────────────────────────────────────
		use super::super::{PointsError, VARIANTS};

		// ── Functions ────────────────────────────────────────────────────────
		const fn assert_eq_impl<T: Eq>() {}

		// ── Tests ────────────────────────────────────────────────────────────
		#[test]
		fn implements_eq() {
			assert_eq_impl::<PointsError>();
		}

		#[test]
		fn reflexive() {
			for err in VARIANTS {
				assert_eq!(err, err);
			}
		}

		#[test]
		fn variants_differ() {
			assert_ne!(PointsError::NegativeError, PointsError::NonFiniteError);
		}
	}

	// ── `Hash for PointsError` Tests ─────────────────────────────────────────
	mod hash {
		// ── Aliases ──────────────────────────────────────────────────────────
		use super::super::{PointsError, VARIANTS};
		use std::{
			collections::HashSet,
			hash::{
				BuildHasher,
				RandomState
			}
		};

		// ── Tests ────────────────────────────────────────────────────────────
		#[test]
		fn equal_values_hash_equal() {
			let state = RandomState::new();

			for err in VARIANTS {
				assert_eq!(state.hash_one(err), state.hash_one(err), "{err:?}");
			}
		}

		#[test]
		fn duplicates_collapse() {
			let set: HashSet<PointsError> = [
				PointsError::NegativeError,
				PointsError::NonFiniteError,
				PointsError::NegativeError,
				PointsError::NonFiniteError
			]
				.into_iter()
				.collect();

			assert_eq!(set.len(), 2);
		}

		#[test]
		fn distinct_in_hash_set() {
			let set: HashSet<PointsError> = VARIANTS.into_iter().collect();

			assert_eq!(set.len(), VARIANTS.len());
		}
	}

	// ── `Display for PointsError` Tests ──────────────────────────────────────
	mod display {
		// ── Aliases ──────────────────────────────────────────────────────────
		use super::super::PointsError;

		// ── Tests ────────────────────────────────────────────────────────────
		#[test]
		fn negative_message() {
			assert_eq!(PointsError::NegativeError.to_string(), "value is negative");
		}

		#[test]
		fn non_finite_message() {
			assert_eq!(PointsError::NonFiniteError.to_string(), "value is not finite");
		}

		#[test]
		fn inline_argument() {
			let err = PointsError::NegativeError;

			assert_eq!(format!("error: {err}"), "error: value is negative");
		}
	}

	// ── `Debug for PointsError` Tests ────────────────────────────────────────
	mod debug {
		// ── Aliases ──────────────────────────────────────────────────────────
		use super::super::PointsError;

		// ── Tests ────────────────────────────────────────────────────────────
		#[test]
		fn names() {
			assert_eq!(format!("{:?}", PointsError::NegativeError), "NegativeError");
			assert_eq!(format!("{:?}", PointsError::NonFiniteError), "NonFiniteError");
		}

		#[test]
		fn inside_result() {
			let result: Result<(), PointsError> = Err(PointsError::NonFiniteError);

			assert_eq!(format!("{result:?}"), "Err(NonFiniteError)");
		}
	}

	// ── `Error for PointsError` Tests ────────────────────────────────────────
	mod error {
		// ── Aliases ──────────────────────────────────────────────────────────
		use super::super::{PointsError, VARIANTS};
		use std::error::Error;

		// ── Tests ────────────────────────────────────────────────────────────
		#[test]
		fn has_no_source() {
			for err in VARIANTS {
				assert!(err.source().is_none(), "{err:?}");
			}
		}

		#[test]
		fn boxes_as_dyn_error() {
			for err in VARIANTS {
				let boxed: Box<dyn Error> = Box::new(err);

				assert_eq!(boxed.to_string(), err.to_string());
			}
		}

		#[test]
		fn works_with_question_mark() {
			fn fails(err: PointsError) -> Result<(), Box<dyn Error>> {
				Err(err)?
			}

			assert_eq!(
				fails(PointsError::NegativeError).unwrap_err().to_string(),
				"value is negative"
			);
			assert_eq!(
				fails(PointsError::NonFiniteError).unwrap_err().to_string(),
				"value is not finite"
			);
		}
	}
}
