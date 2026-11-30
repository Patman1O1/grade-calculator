// ── Aliases ──────────────────────────────────────────────────────────────────
use super::Points;

// ── Constants ────────────────────────────────────────────────────────────────
/// Valid `Points`: zero, fractions, integers, extremes and a subnormal.
const SAMPLES: [f64; 11] = [
	0.0,
	0.5,
	1.0,
	2.5,
	3.75,
	100.0,
	1e-300,
	5e-324,
	f64::EPSILON,
	f64::MIN_POSITIVE,
	f64::MAX
];

/// Finite `f64`s that `Points` must reject as negative, including `-0.0`.
const NEGATIVE: [f64; 6] = [
	-0.0,
	-5e-324,
	-0.5,
	-1.0,
	-100.0,
	f64::MIN
];

/// Every kind of `f64` that `Points` must reject as non-finite.
const NON_FINITE: [f64; 4] = [
	f64::NAN,
	-f64::NAN,
	f64::INFINITY,
	f64::NEG_INFINITY
];

// ── Functions ────────────────────────────────────────────────────────────────
/// Shorthand for a `Points` known to be valid.
fn val(x: f64) -> Points {
	Points::new(x).unwrap()
}

/// What `Points` should make of the raw `f64` result `raw`: `Some(raw)` if it
/// is finite and nonnegative, otherwise `None`.
fn valid(raw: f64) -> Option<f64> {
	(raw.is_finite() && !raw.is_sign_negative()).then_some(raw)
}

/// Asserts that `actual` holds exactly `expected`, down to the sign of zero.
#[track_caller]
fn assert_bits(actual: Points, expected: f64) {
	assert_eq!(
		actual.value().to_bits(),
		expected.to_bits(),
		"{actual:?} is not {expected:?}"
	);
}

/// Asserts that a `checked_*` result agrees with the raw `f64` result `raw`.
#[track_caller]
fn assert_checked(actual: Option<Points>, raw: f64) {
	assert_eq!(
		actual.map(|points| points.value().to_bits()),
		valid(raw).map(f64::to_bits),
		"{actual:?} vs {raw:?}"
	);
}

// ── Method Tests ─────────────────────────────────────────────────────────────
mod methods {
	// ── `is_finite_and_nonneg()` Tests ───────────────────────────────────────
	mod is_finite_and_nonneg {
		// ── Aliases ──────────────────────────────────────────────────────────
		use super::super::{Points, NEGATIVE, NON_FINITE, SAMPLES};

		// ── Tests ────────────────────────────────────────────────────────────
		#[test]
		fn accepts_samples() {
			for x in SAMPLES {
				assert!(Points::is_finite_and_nonneg(x), "{x:?}");
			}
		}

		#[test]
		fn rejects_negative() {
			for x in NEGATIVE {
				assert!(!Points::is_finite_and_nonneg(x), "{x:?}");
			}
		}

		#[test]
		fn rejects_non_finite() {
			for x in NON_FINITE {
				assert!(!Points::is_finite_and_nonneg(x), "{x:?}");
			}
		}

		#[test]
		fn is_const() {
			const OK: bool = Points::is_finite_and_nonneg(1.5);
			const NEG: bool = Points::is_finite_and_nonneg(-1.5);

			assert!(OK);
			assert!(!NEG);
		}
	}

	// ── `new()` Tests ────────────────────────────────────────────────────────
	mod new {
		// ── Aliases ──────────────────────────────────────────────────────────
		use super::super::{Points, NEGATIVE, NON_FINITE, SAMPLES};

		// ── Tests ────────────────────────────────────────────────────────────
		#[test]
		fn accepts_samples() {
			for x in SAMPLES {
				let points = Points::new(x);

				assert!(points.is_some(), "Points::new({x:?}) returned None");
				assert_eq!(points.unwrap().value().to_bits(), x.to_bits(), "{x:?}");
			}
		}

		#[test]
		fn rejects_negative() {
			for x in NEGATIVE {
				assert!(Points::new(x).is_none(), "Points::new({x:?}) returned Some");
			}
		}

		#[test]
		fn rejects_non_finite() {
			for x in NON_FINITE {
				assert!(Points::new(x).is_none(), "Points::new({x:?}) returned Some");
			}
		}

		#[test]
		fn is_const() {
			const POINTS: Option<Points> = Points::new(1.5);
			const NAN: Option<Points> = Points::new(f64::NAN);
			const NEG: Option<Points> = Points::new(-1.5);

			assert_eq!(POINTS.map(Points::value), Some(1.5));
			assert!(NAN.is_none());
			assert!(NEG.is_none());
		}
	}

	// ── `new_unchecked()` Tests ──────────────────────────────────────────────
	mod new_unchecked {
		// ── Aliases ──────────────────────────────────────────────────────────
		use super::super::{assert_bits, Points, SAMPLES};

		// ── Tests ────────────────────────────────────────────────────────────
		#[test]
		fn wraps_samples() {
			for x in SAMPLES {
				// SAFETY: every sample is finite and nonnegative.
				assert_bits(unsafe { Points::new_unchecked(x) }, x);
			}
		}

		#[test]
		fn is_const() {
			// SAFETY: `2.5` is finite and nonnegative.
			const POINTS: Points = unsafe { Points::new_unchecked(2.5) };

			assert_eq!(POINTS.value(), 2.5);
		}

		#[test]
		#[cfg(debug_assertions)]
		#[should_panic(expected = "requires a finite nonnegative value")]
		fn debug_rejects_nan() {
			// SAFETY: deliberately violated; the debug assertion catches it.
			let _ = unsafe { Points::new_unchecked(f64::NAN) };
		}

		#[test]
		#[cfg(debug_assertions)]
		#[should_panic(expected = "requires a finite nonnegative value")]
		fn debug_rejects_negative() {
			// SAFETY: deliberately violated; the debug assertion catches it.
			let _ = unsafe { Points::new_unchecked(-1.0) };
		}

		#[test]
		#[cfg(debug_assertions)]
		#[should_panic(expected = "requires a finite nonnegative value")]
		fn debug_rejects_negative_zero() {
			// SAFETY: deliberately violated; the debug assertion catches it.
			let _ = unsafe { Points::new_unchecked(-0.0) };
		}
	}

	// ── `value()` Tests ──────────────────────────────────────────────────────
	mod value {
		// ── Aliases ──────────────────────────────────────────────────────────
		use super::super::{val, Points, SAMPLES};

		// ── Tests ────────────────────────────────────────────────────────────
		#[test]
		fn round_trips() {
			for x in SAMPLES {
				assert_eq!(val(x).value().to_bits(), x.to_bits(), "{x:?}");
			}
		}

		#[test]
		fn is_const() {
			const GOT: f64 = Points::ONE.value();

			assert_eq!(GOT, 1.0);
		}
	}

	// ── Constant Tests ───────────────────────────────────────────────────────
	mod constants {
		// ── Aliases ──────────────────────────────────────────────────────────
		use super::super::{assert_bits, Points};

		// ── Tests ────────────────────────────────────────────────────────────
		#[test]
		fn match_f64() {
			assert_bits(Points::ZERO, 0.0);
			assert_bits(Points::ONE, 1.0);
			assert_bits(Points::MIN, 0.0);
			assert_bits(Points::MAX, f64::MAX);
			assert_bits(Points::EPSILON, f64::EPSILON);
		}

		#[test]
		fn min_is_zero() {
			assert_eq!(Points::MIN, Points::ZERO);
		}

		#[test]
		fn all_valid() {
			for points in [Points::ZERO, Points::ONE, Points::MIN, Points::MAX, Points::EPSILON] {
				assert!(Points::is_finite_and_nonneg(points.value()), "{points:?}");
			}
		}

		#[test]
		fn zero_is_positive() {
			assert!(Points::ZERO.is_sign_positive());
		}
	}

	// ── `checked_add()` Tests ────────────────────────────────────────────────
	mod checked_add {
		// ── Aliases ──────────────────────────────────────────────────────────
		use super::super::{assert_checked, val, Points, SAMPLES};

		// ── Tests ────────────────────────────────────────────────────────────
		#[test]
		fn matches_f64() {
			for a in SAMPLES {
				for b in SAMPLES {
					assert_checked(val(a).checked_add(val(b)), a + b);
				}
			}
		}

		#[test]
		fn overflow_is_none() {
			assert_eq!(Points::MAX.checked_add(Points::MAX), None);
		}

		#[test]
		fn is_const() {
			const SUM: Option<Points> = Points::ONE.checked_add(Points::ONE);

			assert_eq!(SUM, Some(val(2.0)));
		}
	}

	// ── `checked_sub()` Tests ────────────────────────────────────────────────
	mod checked_sub {
		// ── Aliases ──────────────────────────────────────────────────────────
		use super::super::{assert_bits, assert_checked, val, Points, SAMPLES};

		// ── Tests ────────────────────────────────────────────────────────────
		#[test]
		fn matches_f64() {
			for a in SAMPLES {
				for b in SAMPLES {
					assert_checked(val(a).checked_sub(val(b)), a - b);
				}
			}
		}

		#[test]
		fn negative_is_none() {
			assert_eq!(Points::ZERO.checked_sub(Points::ONE), None);
			assert_eq!(Points::ONE.checked_sub(Points::MAX), None);
			assert_eq!(Points::ZERO.checked_sub(val(5e-324)), None);
		}

		#[test]
		fn equal_is_positive_zero() {
			for x in SAMPLES {
				assert_bits(val(x).checked_sub(val(x)).unwrap(), 0.0);
			}
		}

		#[test]
		fn is_const() {
			const DIFF: Option<Points> = Points::ONE.checked_sub(Points::ONE);

			assert_eq!(DIFF, Some(Points::ZERO));
		}
	}

	// ── `checked_mul()` Tests ────────────────────────────────────────────────
	mod checked_mul {
		// ── Aliases ──────────────────────────────────────────────────────────
		use super::super::{assert_bits, assert_checked, val, Points, SAMPLES};

		// ── Tests ────────────────────────────────────────────────────────────
		#[test]
		fn matches_f64() {
			for a in SAMPLES {
				for b in SAMPLES {
					assert_checked(val(a).checked_mul(val(b)), a * b);
				}
			}
		}

		#[test]
		fn overflow_is_none() {
			assert_eq!(Points::MAX.checked_mul(val(2.0)), None);
			assert_eq!(Points::MAX.checked_mul(Points::MAX), None);
		}

		#[test]
		fn underflow_is_positive_zero() {
			assert_bits(val(5e-324).checked_mul(val(0.5)).unwrap(), 0.0);
		}

		#[test]
		fn is_const() {
			const PRODUCT: Option<Points> = Points::ONE.checked_mul(Points::ZERO);

			assert_eq!(PRODUCT, Some(Points::ZERO));
		}
	}

	// ── `checked_div()` Tests ────────────────────────────────────────────────
	mod checked_div {
		// ── Aliases ──────────────────────────────────────────────────────────
		use super::super::{assert_checked, val, Points, SAMPLES};

		// ── Tests ────────────────────────────────────────────────────────────
		#[test]
		fn matches_f64() {
			for a in SAMPLES {
				for b in SAMPLES {
					assert_checked(val(a).checked_div(val(b)), a / b);
				}
			}
		}

		#[test]
		fn zero_divisor_is_none() {
			assert_eq!(Points::ONE.checked_div(Points::ZERO), None);
			assert_eq!(Points::ZERO.checked_div(Points::ZERO), None);
		}

		#[test]
		fn overflow_is_none() {
			assert_eq!(Points::MAX.checked_div(val(0.5)), None);
		}

		#[test]
		fn is_const() {
			const QUOTIENT: Option<Points> = Points::ONE.checked_div(Points::ZERO);

			assert_eq!(QUOTIENT, None);
		}
	}

	// ── `checked_rem()` Tests ────────────────────────────────────────────────
	mod checked_rem {
		// ── Aliases ──────────────────────────────────────────────────────────
		use super::super::{assert_checked, val, Points, SAMPLES};

		// ── Tests ────────────────────────────────────────────────────────────
		#[test]
		fn matches_f64() {
			for a in SAMPLES {
				for b in SAMPLES {
					assert_checked(val(a).checked_rem(val(b)), a % b);
				}
			}
		}

		#[test]
		fn zero_divisor_is_none() {
			assert_eq!(Points::ONE.checked_rem(Points::ZERO), None);
			assert_eq!(Points::ZERO.checked_rem(Points::ZERO), None);
		}

		#[test]
		fn example() {
			assert_eq!(val(7.5).checked_rem(val(2.0)), Some(val(1.5)));
		}

		#[test]
		fn is_const() {
			const REM: Option<Points> = Points::ONE.checked_rem(Points::ONE);

			assert_eq!(REM, Some(Points::ZERO));
		}
	}

	// ── `abs()` Tests ────────────────────────────────────────────────────────
	mod abs {
		// ── Aliases ──────────────────────────────────────────────────────────
		use super::super::{assert_bits, val, Points, SAMPLES};

		// ── Tests ────────────────────────────────────────────────────────────
		#[test]
		fn is_identity() {
			for x in SAMPLES {
				assert_bits(val(x).abs(), x);
			}
		}

		#[test]
		fn is_const() {
			const ABS: Points = Points::MAX.abs();

			assert_eq!(ABS, Points::MAX);
		}
	}

	// ── `signum()` Tests ─────────────────────────────────────────────────────
	mod signum {
		// ── Aliases ──────────────────────────────────────────────────────────
		use super::super::{assert_bits, val, Points, SAMPLES};

		// ── Tests ────────────────────────────────────────────────────────────
		#[test]
		fn matches_f64() {
			for x in SAMPLES {
				assert_bits(val(x).signum(), x.signum());
			}
		}

		#[test]
		fn always_one() {
			for x in SAMPLES {
				assert_eq!(val(x).signum(), Points::ONE, "{x:?}");
			}
		}

		#[test]
		fn is_const() {
			const SIGNUM: Points = Points::ZERO.signum();

			assert_eq!(SIGNUM, Points::ONE);
		}
	}

	// ── `is_sign_positive()` Tests ───────────────────────────────────────────
	mod is_sign_positive {
		// ── Aliases ──────────────────────────────────────────────────────────
		use super::super::{val, Points, SAMPLES};

		// ── Tests ────────────────────────────────────────────────────────────
		#[test]
		fn always_true() {
			for x in SAMPLES {
				assert!(val(x).is_sign_positive(), "{x:?}");
			}
		}

		#[test]
		fn is_const() {
			const IS_POSITIVE: bool = Points::MAX.is_sign_positive();

			assert!(IS_POSITIVE);
		}
	}

	// ── `is_zero()` Tests ────────────────────────────────────────────────────
	mod is_zero {
		// ── Aliases ──────────────────────────────────────────────────────────
		use super::super::{val, Points, SAMPLES};

		// ── Tests ────────────────────────────────────────────────────────────
		#[test]
		fn only_zero() {
			for x in SAMPLES {
				assert_eq!(val(x).is_zero(), x == 0.0, "{x:?}");
			}
		}

		#[test]
		fn smallest_positive_is_not_zero() {
			assert!(!val(5e-324).is_zero());
		}

		#[test]
		fn is_const() {
			const IS_ZERO: bool = Points::ZERO.is_zero();
			const ONE_IS_ZERO: bool = Points::ONE.is_zero();

			assert!(IS_ZERO);
			assert!(!ONE_IS_ZERO);
		}
	}

	// ── `approx_eq()` Tests ──────────────────────────────────────────────────
	mod approx_eq {
		// ── Aliases ──────────────────────────────────────────────────────────
		use super::super::{val, Points, SAMPLES};

		// ── Constants ────────────────────────────────────────────────────────
		/// The largest gap `approx_eq()` treats as equal.
		const TOLERANCE: f64 = 1.0E-9;

		// ── Tests ────────────────────────────────────────────────────────────
		#[test]
		fn matches_f64() {
			for a in SAMPLES {
				for b in SAMPLES {
					assert_eq!(
						val(a).approx_eq(val(b)),
						(a - b).abs() <= TOLERANCE,
						"{a:?} vs {b:?}"
					);
				}
			}
		}

		#[test]
		fn reflexive() {
			for x in SAMPLES {
				assert!(val(x).approx_eq(val(x)), "{x:?}");
			}
		}

		#[test]
		fn symmetric() {
			for a in SAMPLES {
				for b in SAMPLES {
					assert_eq!(
						val(a).approx_eq(val(b)),
						val(b).approx_eq(val(a)),
						"{a:?} vs {b:?}"
					);
				}
			}
		}

		#[test]
		fn implied_by_eq() {
			for a in SAMPLES {
				for b in SAMPLES {
					if val(a) == val(b) {
						assert!(val(a).approx_eq(val(b)), "{a:?} == {b:?}");
					}
				}
			}
		}

		#[test]
		fn within_tolerance() {
			assert!(Points::ONE.approx_eq(val(1.0 + 5.0E-10)));
			assert!(val(90.0).approx_eq(val(89.999_999_999_5)));
			assert!(val(100.0).approx_eq(val(100.0 - 1.0E-10)));
		}

		#[test]
		fn outside_tolerance() {
			assert!(!Points::ONE.approx_eq(val(1.0 + 2.0E-9)));
			assert!(!val(90.0).approx_eq(val(89.999_999_99)));
			assert!(!Points::ZERO.approx_eq(Points::ONE));
		}

		#[test]
		fn boundary_is_inclusive() {
			assert!(Points::ZERO.approx_eq(val(TOLERANCE)));
			assert!(!Points::ZERO.approx_eq(val(TOLERANCE.next_up())));
		}

		#[test]
		fn tiny_values_are_approx_zero() {
			for x in [5e-324, 1e-300, f64::MIN_POSITIVE, f64::EPSILON] {
				assert!(Points::ZERO.approx_eq(val(x)), "{x:?}");
			}
		}

		#[test]
		fn tolerance_is_absolute() {
			// Neighbouring large values differ by more than the tolerance.
			let big = 1.0E12;

			assert!(!val(big).approx_eq(val(big.next_up())));
		}

		#[test]
		fn extremes_do_not_overflow() {
			assert!(Points::MAX.approx_eq(Points::MAX));
			assert!(!Points::MAX.approx_eq(Points::ZERO));
			assert!(!Points::ZERO.approx_eq(Points::MAX));
		}

		#[test]
		fn not_transitive() {
			let (a, b, c) = (Points::ZERO, val(6.0E-10), val(1.2E-9));

			assert!(a.approx_eq(b));
			assert!(b.approx_eq(c));
			assert!(!a.approx_eq(c));
		}

		#[test]
		fn is_const() {
			const CLOSE: bool = Points::ONE.approx_eq(Points::ONE);
			const FAR: bool = Points::ZERO.approx_eq(Points::ONE);

			assert!(CLOSE);
			assert!(!FAR);
		}
	}
}

// ── Representation Tests ─────────────────────────────────────────────────────
mod repr {
	// ── Aliases ──────────────────────────────────────────────────────────────
	use super::{val, Points, SAMPLES};
	use core::mem;

	// ── Tests ────────────────────────────────────────────────────────────────
	#[test]
	fn layout_matches_f64() {
		assert_eq!(mem::size_of::<Points>(), mem::size_of::<f64>());
		assert_eq!(mem::align_of::<Points>(), mem::align_of::<f64>());
	}

	#[test]
	fn transparent() {
		for x in SAMPLES {
			// SAFETY: `Points` is `#[repr(transparent)]` over `f64`.
			let raw: f64 = unsafe { mem::transmute(val(x)) };

			assert_eq!(raw.to_bits(), x.to_bits(), "{x:?}");
		}
	}

	#[test]
	fn option_has_no_niche() {
		// Every `f64` bit pattern is a valid `Points` to the compiler, so
		// `Option<Points>` needs its own tag.
		assert_eq!(mem::size_of::<Option<Points>>(), 2 * mem::size_of::<f64>());
	}
}

// ── Trait Tests ──────────────────────────────────────────────────────────────
mod traits {
	// ── `Default for Points` Tests ───────────────────────────────────────────
	mod default {
		// ── Aliases ──────────────────────────────────────────────────────────
		use super::super::{assert_bits, Points};

		// ── Tests ────────────────────────────────────────────────────────────
		#[test]
		fn matches_f64() {
			assert_bits(Points::default(), f64::default());
		}

		#[test]
		fn is_zero() {
			assert_eq!(Points::default(), Points::ZERO);
		}

		#[test]
		fn via_trait() {
			let points: Points = Default::default();

			assert_eq!(points, Points::ZERO);
		}

		#[test]
		fn fills_default_collections() {
			let values: [Points; 3] = Default::default();

			assert_eq!(values, [Points::ZERO; 3]);
		}
	}

	// ── `Clone for Points` Tests ─────────────────────────────────────────────
	mod clone {
		// ── Aliases ──────────────────────────────────────────────────────────
		use super::super::{assert_bits, val, SAMPLES};

		// ── Tests ────────────────────────────────────────────────────────────
		#[test]
		fn preserves_bits() {
			for x in SAMPLES {
				assert_bits(Clone::clone(&val(x)), x);
			}
		}
	}

	// ── `Copy for Points` Tests ──────────────────────────────────────────────
	mod copy {
		// ── Aliases ──────────────────────────────────────────────────────────
		use super::super::{assert_bits, val, Points, SAMPLES};

		// ── Functions ────────────────────────────────────────────────────────
		const fn assert_copy<T: Copy>() {}

		// ── Tests ────────────────────────────────────────────────────────────
		#[test]
		fn implements_copy() {
			assert_copy::<Points>();
		}

		#[test]
		fn usable_after_move() {
			let points = val(2.5);
			let moved = points;

			assert_eq!(points, moved);
		}

		#[test]
		fn matches_clone() {
			for x in SAMPLES {
				let points = val(x);
				let copy = points;

				assert_bits(copy, Clone::clone(&points).value());
			}
		}
	}

	// ── `PartialEq for Points` Tests ─────────────────────────────────────────
	mod partial_eq {
		// ── `PartialEq::eq()` Tests ──────────────────────────────────────────
		mod eq {
			// ── Aliases ──────────────────────────────────────────────────────
			use super::super::super::{val, SAMPLES};

			// ── Tests ────────────────────────────────────────────────────────
			#[test]
			fn matches_f64() {
				for a in SAMPLES {
					for b in SAMPLES {
						assert_eq!(val(a) == val(b), a == b, "{a:?} == {b:?}");
					}
				}
			}

			#[test]
			fn symmetric() {
				for a in SAMPLES {
					for b in SAMPLES {
						assert_eq!(val(a) == val(b), val(b) == val(a), "{a:?} vs {b:?}");
					}
				}
			}
		}

		// ── `PartialEq::ne()` Tests ──────────────────────────────────────────
		mod ne {
			// ── Aliases ──────────────────────────────────────────────────────
			use super::super::super::{val, SAMPLES};

			// ── Tests ────────────────────────────────────────────────────────
			#[test]
			fn matches_f64() {
				for a in SAMPLES {
					for b in SAMPLES {
						assert_eq!(val(a) != val(b), a != b, "{a:?} != {b:?}");
					}
				}
			}
		}
	}

	// ── `Eq for Points` Tests ────────────────────────────────────────────────
	mod eq {
		// ── Aliases ──────────────────────────────────────────────────────────
		use super::super::{val, Points, SAMPLES};

		// ── Functions ────────────────────────────────────────────────────────
		const fn assert_eq_impl<T: Eq>() {}

		// ── Tests ────────────────────────────────────────────────────────────
		#[test]
		fn implements_eq() {
			assert_eq_impl::<Points>();
		}

		#[test]
		fn reflexive() {
			for x in SAMPLES {
				assert_eq!(val(x), val(x));
			}
		}

		#[test]
		fn transitive() {
			for a in SAMPLES {
				for b in SAMPLES {
					for c in SAMPLES {
						if val(a) == val(b) && val(b) == val(c) {
							assert_eq!(val(a), val(c), "{a:?} == {b:?} == {c:?}");
						}
					}
				}
			}
		}
	}

	// ── `Hash for Points` Tests ──────────────────────────────────────────────
	mod hash {
		// ── Aliases ──────────────────────────────────────────────────────────
		use super::super::{val, Points, SAMPLES};
		use std::{
			collections::HashSet,
			hash::{BuildHasher, Hash, RandomState}
		};

		// ── Functions ────────────────────────────────────────────────────────
		const fn assert_hash<T: Hash>() {}

		// ── Tests ────────────────────────────────────────────────────────────
		#[test]
		fn implements_hash() {
			assert_hash::<Points>();
		}

		#[test]
		fn equal_values_hash_equal() {
			let state = RandomState::new();

			for a in SAMPLES {
				for b in SAMPLES {
					if val(a) == val(b) {
						assert_eq!(
							state.hash_one(val(a)),
							state.hash_one(val(b)),
							"{a:?} vs {b:?}"
						);
					}
				}
			}
		}

		#[test]
		fn zero_hashes_like_zero_bits() {
			let state = RandomState::new();

			assert_eq!(state.hash_one(Points::ZERO), state.hash_one(0_u64));
		}

		#[test]
		fn distinct_in_hash_set() {
			let set: HashSet<Points> = SAMPLES.into_iter().map(val).collect();

			assert_eq!(set.len(), SAMPLES.len());

			for x in SAMPLES {
				assert!(set.contains(&val(x)), "{x:?} missing from set");
			}
		}

		#[test]
		fn duplicates_collapse() {
			let set: HashSet<Points> = [
				val(0.0),
				val(1.5),
				Points::ZERO,
				val(1.5)
			]
				.into_iter()
				.collect();

			assert_eq!(set.len(), 2);
		}
	}

	// ── `PartialOrd for Points` Tests ────────────────────────────────────────
	mod partial_ord {
		// ── `PartialOrd::partial_cmp()` Tests ────────────────────────────────
		mod partial_cmp {
			// ── Aliases ──────────────────────────────────────────────────────
			use super::super::super::{val, Points, SAMPLES};
			use core::cmp::Ordering;

			// ── Tests ────────────────────────────────────────────────────────
			#[test]
			fn matches_f64() {
				for a in SAMPLES {
					for b in SAMPLES {
						assert_eq!(
							val(a).partial_cmp(&val(b)),
							a.partial_cmp(&b),
							"{a:?} vs {b:?}"
						);
					}
				}
			}

			#[test]
			fn matches_cmp() {
				for a in SAMPLES {
					for b in SAMPLES {
						assert_eq!(val(a).partial_cmp(&val(b)), Some(val(a).cmp(&val(b))));
					}
				}
			}

			#[test]
			fn min_is_least() {
				assert_eq!(Points::MIN.partial_cmp(&Points::MAX), Some(Ordering::Less));
			}
		}

		// ── `PartialOrd::lt()` Tests ─────────────────────────────────────────
		mod lt {
			// ── Aliases ──────────────────────────────────────────────────────
			use super::super::super::{val, SAMPLES};

			// ── Tests ────────────────────────────────────────────────────────
			#[test]
			fn matches_f64() {
				for a in SAMPLES {
					for b in SAMPLES {
						assert_eq!(val(a) < val(b), a < b, "{a:?} < {b:?}");
					}
				}
			}
		}

		// ── `PartialOrd::le()` Tests ─────────────────────────────────────────
		mod le {
			// ── Aliases ──────────────────────────────────────────────────────
			use super::super::super::{val, SAMPLES};

			// ── Tests ────────────────────────────────────────────────────────
			#[test]
			fn matches_f64() {
				for a in SAMPLES {
					for b in SAMPLES {
						assert_eq!(val(a) <= val(b), a <= b, "{a:?} <= {b:?}");
					}
				}
			}
		}

		// ── `PartialOrd::gt()` Tests ─────────────────────────────────────────
		mod gt {
			// ── Aliases ──────────────────────────────────────────────────────
			use super::super::super::{val, SAMPLES};

			// ── Tests ────────────────────────────────────────────────────────
			#[test]
			fn matches_f64() {
				for a in SAMPLES {
					for b in SAMPLES {
						assert_eq!(val(a) > val(b), a > b, "{a:?} > {b:?}");
					}
				}
			}
		}

		// ── `PartialOrd::ge()` Tests ─────────────────────────────────────────
		mod ge {
			// ── Aliases ──────────────────────────────────────────────────────
			use super::super::super::{val, SAMPLES};

			// ── Tests ────────────────────────────────────────────────────────
			#[test]
			fn matches_f64() {
				for a in SAMPLES {
					for b in SAMPLES {
						assert_eq!(val(a) >= val(b), a >= b, "{a:?} >= {b:?}");
					}
				}
			}
		}
	}

	// ── `Ord for Points` Tests ───────────────────────────────────────────────
	mod ord {
		// ── Aliases ──────────────────────────────────────────────────────────
		use super::super::{val, Points, SAMPLES};
		use core::cmp::Ordering;

		// ── Functions ────────────────────────────────────────────────────────
		const fn assert_ord<T: Ord>() {}

		// ── Tests ────────────────────────────────────────────────────────────
		#[test]
		fn implements_ord() {
			assert_ord::<Points>();
		}

		#[test]
		fn cmp() {
			assert_eq!(val(0.5).cmp(&val(1.0)), Ordering::Less);
			assert_eq!(val(1.0).cmp(&val(1.0)), Ordering::Equal);
			assert_eq!(val(1.0).cmp(&val(0.5)), Ordering::Greater);
		}

		#[test]
		fn consistent_with_eq() {
			for a in SAMPLES {
				for b in SAMPLES {
					assert_eq!(
						val(a).cmp(&val(b)) == Ordering::Equal,
						val(a) == val(b),
						"{a:?} vs {b:?}"
					);
				}
			}
		}

		#[test]
		fn antisymmetric() {
			for a in SAMPLES {
				for b in SAMPLES {
					assert_eq!(val(a).cmp(&val(b)), val(b).cmp(&val(a)).reverse());
				}
			}
		}

		#[test]
		fn transitive() {
			for a in SAMPLES {
				for b in SAMPLES {
					for c in SAMPLES {
						if val(a) < val(b) && val(b) < val(c) {
							assert!(val(a) < val(c), "{a:?} < {b:?} < {c:?}");
						}
					}
				}
			}
		}

		#[test]
		fn max() {
			assert_eq!(val(1.0).max(val(2.0)), val(2.0));
			assert_eq!(SAMPLES.into_iter().map(val).max(), Some(Points::MAX));
		}

		#[test]
		fn min() {
			assert_eq!(val(2.0).min(val(1.0)), val(1.0));
			assert_eq!(SAMPLES.into_iter().map(val).min(), Some(Points::MIN));
		}

		#[test]
		fn clamp() {
			assert_eq!(val(0.25).clamp(val(0.5), Points::ONE), val(0.5));
			assert_eq!(val(0.75).clamp(val(0.5), Points::ONE), val(0.75));
			assert_eq!(val(5.0).clamp(val(0.5), Points::ONE), Points::ONE);
		}

		#[test]
		fn sorts_like_f64() {
			let mut values = SAMPLES.map(val);
			let mut floats = SAMPLES;

			values.sort();
			floats.sort_by(|a, b| a.partial_cmp(b).unwrap());

			assert_eq!(values.map(|points| points.value().to_bits()), floats.map(f64::to_bits));
		}
	}

	// ── `Display for Points` Tests ───────────────────────────────────────────
	mod display {
		// ── Aliases ──────────────────────────────────────────────────────────
		use super::super::{val, Points, SAMPLES};

		// ── Tests ────────────────────────────────────────────────────────────
		#[test]
		fn matches_f64() {
			for x in SAMPLES {
				assert_eq!(val(x).to_string(), x.to_string());
			}
		}

		#[test]
		fn drops_trailing_zero() {
			assert_eq!(Points::ONE.to_string(), "1");
			assert_eq!(Points::ZERO.to_string(), "0");
		}

		#[test]
		fn inline_argument() {
			let points = val(92.5);

			assert_eq!(format!("Score: {points}%"), "Score: 92.5%");
		}

		#[test]
		fn honors_width() {
			for x in SAMPLES {
				let points = val(x);

				assert_eq!(format!("{points:>12}"), format!("{x:>12}"));
				assert_eq!(format!("{points:-^12}"), format!("{x:-^12}"));
				assert_eq!(format!("{points:<12}"), format!("{x:<12}"));
				assert_eq!(format!("{points:012}"), format!("{x:012}"));
			}
		}

		#[test]
		fn honors_precision() {
			for x in SAMPLES {
				assert_eq!(format!("{:.3}", val(x)), format!("{x:.3}"));
			}

			assert_eq!(format!("{:.2}", val(2.0 / 3.0)), "0.67");
		}

		#[test]
		fn honors_sign() {
			for x in SAMPLES {
				assert_eq!(format!("{:+}", val(x)), format!("{x:+}"));
			}

			assert_eq!(format!("{:+}", Points::ONE), "+1");
		}
	}

	// ── `Debug for Points` Tests ─────────────────────────────────────────────
	mod debug {
		// ── Aliases ──────────────────────────────────────────────────────────
		use super::super::{val, Points, SAMPLES};

		// ── Tests ────────────────────────────────────────────────────────────
		#[test]
		fn matches_f64() {
			for x in SAMPLES {
				assert_eq!(format!("{:?}", val(x)), format!("{x:?}"));
			}
		}

		#[test]
		fn alternate_matches_f64() {
			for x in SAMPLES {
				assert_eq!(format!("{:#?}", val(x)), format!("{x:#?}"));
			}
		}

		#[test]
		fn keeps_decimal_point() {
			assert_eq!(format!("{:?}", Points::ONE), "1.0");
		}

		#[test]
		fn inside_option() {
			assert_eq!(format!("{:?}", Some(val(1.5))), "Some(1.5)");
			assert_eq!(format!("{:?}", None::<Points>), "None");
		}

		#[test]
		fn inside_collection() {
			assert_eq!(format!("{:?}", [val(1.0), val(2.5)]), "[1.0, 2.5]");
		}

		#[test]
		fn inside_struct() {
			#[derive(Debug)]
			#[allow(dead_code)]
			struct Item {
				score: Points
			}

			assert_eq!(
				format!("{:?}", Item { score: val(92.5) }),
				"Item { score: 92.5 }"
			);
		}
	}

	// ── `LowerExp for Points` Tests ──────────────────────────────────────────
	mod lower_exp {
		// ── Aliases ──────────────────────────────────────────────────────────
		use super::super::{val, SAMPLES};

		// ── Tests ────────────────────────────────────────────────────────────
		#[test]
		fn matches_f64() {
			for x in SAMPLES {
				assert_eq!(format!("{:e}", val(x)), format!("{x:e}"));
				assert_eq!(format!("{:.2e}", val(x)), format!("{x:.2e}"));
			}
		}

		#[test]
		fn example() {
			assert_eq!(format!("{:e}", val(1500.0)), "1.5e3");
		}
	}

	// ── `UpperExp for Points` Tests ──────────────────────────────────────────
	mod upper_exp {
		// ── Aliases ──────────────────────────────────────────────────────────
		use super::super::{val, SAMPLES};

		// ── Tests ────────────────────────────────────────────────────────────
		#[test]
		fn matches_f64() {
			for x in SAMPLES {
				assert_eq!(format!("{:E}", val(x)), format!("{x:E}"));
				assert_eq!(format!("{:.2E}", val(x)), format!("{x:.2E}"));
			}
		}

		#[test]
		fn example() {
			assert_eq!(format!("{:E}", val(1500.0)), "1.5E3");
		}
	}

	// ── `Add for Points` Tests ───────────────────────────────────────────────
	mod add {
		// ── Aliases ──────────────────────────────────────────────────────────
		use super::super::{assert_bits, val, valid, Points, SAMPLES};

		// ── Tests ────────────────────────────────────────────────────────────
		#[test]
		fn matches_f64() {
			for a in SAMPLES {
				for b in SAMPLES {
					if let Some(expected) = valid(a + b) {
						assert_bits(val(a) + val(b), expected);
					}
				}
			}
		}

		#[test]
		fn by_reference() {
			let (a, b) = (val(1.5), val(2.25));

			assert_eq!(a + &b, val(3.75));
			assert_eq!(&a + b, val(3.75));
			assert_eq!(&a + &b, val(3.75));
		}

		#[test]
		#[should_panic(expected = "value is not finite: `1.7976931348623157e308 + 1.7976931348623157e308`")]
		fn overflow_panics() {
			let _ = Points::MAX + Points::MAX;
		}
	}

	// ── `AddAssign for Points` Tests ─────────────────────────────────────────
	mod add_assign {
		// ── Aliases ──────────────────────────────────────────────────────────
		use super::super::{assert_bits, val, valid, Points, SAMPLES};

		// ── Tests ────────────────────────────────────────────────────────────
		#[test]
		fn matches_add() {
			for a in SAMPLES {
				for b in SAMPLES {
					if let Some(expected) = valid(a + b) {
						let mut lhs = val(a);

						lhs += val(b);

						assert_bits(lhs, expected);
					}
				}
			}
		}

		#[test]
		fn by_reference() {
			let mut points = val(1.0);

			points += &val(0.5);

			assert_eq!(points, val(1.5));
		}

		#[test]
		#[should_panic(expected = "value is not finite")]
		fn overflow_panics() {
			let mut points = Points::MAX;

			points += Points::MAX;
		}
	}

	// ── `Sub for Points` Tests ───────────────────────────────────────────────
	mod sub {
		// ── Aliases ──────────────────────────────────────────────────────────
		use super::super::{assert_bits, val, valid, Points, SAMPLES};

		// ── Tests ────────────────────────────────────────────────────────────
		#[test]
		fn matches_f64() {
			for a in SAMPLES {
				for b in SAMPLES {
					if let Some(expected) = valid(a - b) {
						assert_bits(val(a) - val(b), expected);
					}
				}
			}
		}

		#[test]
		fn by_reference() {
			let (a, b) = (val(3.75), val(1.5));

			assert_eq!(a - &b, val(2.25));
			assert_eq!(&a - b, val(2.25));
			assert_eq!(&a - &b, val(2.25));
		}

		#[test]
		fn self_is_positive_zero() {
			assert_bits(val(2.5) - val(2.5), 0.0);
		}

		#[test]
		#[should_panic(expected = "value is negative: `1.0 - 2.0`")]
		fn negative_panics() {
			let _ = Points::ONE - val(2.0);
		}

		#[test]
		#[should_panic(expected = "value is negative: `0.0 - 5e-324`")]
		fn tiny_negative_panics() {
			let _ = Points::ZERO - val(5e-324);
		}
	}

	// ── `SubAssign for Points` Tests ─────────────────────────────────────────
	mod sub_assign {
		// ── Aliases ──────────────────────────────────────────────────────────
		use super::super::{assert_bits, val, valid, Points, SAMPLES};

		// ── Tests ────────────────────────────────────────────────────────────
		#[test]
		fn matches_sub() {
			for a in SAMPLES {
				for b in SAMPLES {
					if let Some(expected) = valid(a - b) {
						let mut lhs = val(a);

						lhs -= val(b);

						assert_bits(lhs, expected);
					}
				}
			}
		}

		#[test]
		fn by_reference() {
			let mut points = val(1.0);

			points -= &val(0.25);

			assert_eq!(points, val(0.75));
		}

		#[test]
		#[should_panic(expected = "value is negative")]
		fn negative_panics() {
			let mut points = Points::ZERO;

			points -= Points::MAX;
		}
	}

	// ── `Mul for Points` Tests ───────────────────────────────────────────────
	mod mul {
		// ── Aliases ──────────────────────────────────────────────────────────
		use super::super::{assert_bits, val, valid, Points, SAMPLES};

		// ── Tests ────────────────────────────────────────────────────────────
		#[test]
		fn matches_f64() {
			for a in SAMPLES {
				for b in SAMPLES {
					if let Some(expected) = valid(a * b) {
						assert_bits(val(a) * val(b), expected);
					}
				}
			}
		}

		#[test]
		fn by_reference() {
			let (a, b) = (val(1.5), val(2.0));

			assert_eq!(a * &b, val(3.0));
			assert_eq!(&a * b, val(3.0));
			assert_eq!(&a * &b, val(3.0));
		}

		#[test]
		fn by_zero_is_positive_zero() {
			assert_bits(Points::MAX * Points::ZERO, 0.0);
		}

		#[test]
		#[should_panic(expected = "value is not finite: `1.7976931348623157e308 * 2.0`")]
		fn overflow_panics() {
			let _ = Points::MAX * val(2.0);
		}
	}

	// ── `MulAssign for Points` Tests ─────────────────────────────────────────
	mod mul_assign {
		// ── Aliases ──────────────────────────────────────────────────────────
		use super::super::{assert_bits, val, valid, Points, SAMPLES};

		// ── Tests ────────────────────────────────────────────────────────────
		#[test]
		fn matches_mul() {
			for a in SAMPLES {
				for b in SAMPLES {
					if let Some(expected) = valid(a * b) {
						let mut lhs = val(a);

						lhs *= val(b);

						assert_bits(lhs, expected);
					}
				}
			}
		}

		#[test]
		fn by_reference() {
			let mut points = val(1.5);

			points *= &val(4.0);

			assert_eq!(points, val(6.0));
		}

		#[test]
		#[should_panic(expected = "value is not finite")]
		fn overflow_panics() {
			let mut points = Points::MAX;

			points *= Points::MAX;
		}
	}

	// ── `Div for Points` Tests ───────────────────────────────────────────────
	mod div {
		// ── Aliases ──────────────────────────────────────────────────────────
		use super::super::{assert_bits, val, valid, Points, SAMPLES};

		// ── Tests ────────────────────────────────────────────────────────────
		#[test]
		fn matches_f64() {
			for a in SAMPLES {
				for b in SAMPLES {
					if let Some(expected) = valid(a / b) {
						assert_bits(val(a) / val(b), expected);
					}
				}
			}
		}

		#[test]
		fn by_reference() {
			let (a, b) = (val(3.0), val(4.0));

			assert_eq!(a / &b, val(0.75));
			assert_eq!(&a / b, val(0.75));
			assert_eq!(&a / &b, val(0.75));
		}

		#[test]
		#[should_panic(expected = "value is not finite: `1.0 / 0.0`")]
		fn zero_divisor_panics() {
			let _ = Points::ONE / Points::ZERO;
		}

		#[test]
		#[should_panic(expected = "value is not finite: `0.0 / 0.0`")]
		fn zero_by_zero_panics() {
			let _ = Points::ZERO / Points::ZERO;
		}

		#[test]
		#[should_panic(expected = "value is not finite")]
		fn overflow_panics() {
			let _ = Points::MAX / val(0.5);
		}
	}

	// ── `DivAssign for Points` Tests ─────────────────────────────────────────
	mod div_assign {
		// ── Aliases ──────────────────────────────────────────────────────────
		use super::super::{assert_bits, val, valid, Points, SAMPLES};

		// ── Tests ────────────────────────────────────────────────────────────
		#[test]
		fn matches_div() {
			for a in SAMPLES {
				for b in SAMPLES {
					if let Some(expected) = valid(a / b) {
						let mut lhs = val(a);

						lhs /= val(b);

						assert_bits(lhs, expected);
					}
				}
			}
		}

		#[test]
		fn by_reference() {
			let mut points = val(3.0);

			points /= &val(2.0);

			assert_eq!(points, val(1.5));
		}

		#[test]
		#[should_panic(expected = "value is not finite")]
		fn zero_divisor_panics() {
			let mut points = Points::ONE;

			points /= Points::ZERO;
		}
	}

	// ── `Rem for Points` Tests ───────────────────────────────────────────────
	mod rem {
		// ── Aliases ──────────────────────────────────────────────────────────
		use super::super::{assert_bits, val, valid, Points, SAMPLES};

		// ── Tests ────────────────────────────────────────────────────────────
		#[test]
		fn matches_f64() {
			for a in SAMPLES {
				for b in SAMPLES {
					if let Some(expected) = valid(a % b) {
						assert_bits(val(a) % val(b), expected);
					}
				}
			}
		}

		#[test]
		fn by_reference() {
			let (a, b) = (val(7.5), val(2.0));

			assert_eq!(a % &b, val(1.5));
			assert_eq!(&a % b, val(1.5));
			assert_eq!(&a % &b, val(1.5));
		}

		#[test]
		#[should_panic(expected = "value is not finite: `1.0 % 0.0`")]
		fn zero_divisor_panics() {
			let _ = Points::ONE % Points::ZERO;
		}
	}

	// ── `RemAssign for Points` Tests ─────────────────────────────────────────
	mod rem_assign {
		// ── Aliases ──────────────────────────────────────────────────────────
		use super::super::{assert_bits, val, valid, Points, SAMPLES};

		// ── Tests ────────────────────────────────────────────────────────────
		#[test]
		fn matches_rem() {
			for a in SAMPLES {
				for b in SAMPLES {
					if let Some(expected) = valid(a % b) {
						let mut lhs = val(a);

						lhs %= val(b);

						assert_bits(lhs, expected);
					}
				}
			}
		}

		#[test]
		fn by_reference() {
			let mut points = val(7.5);

			points %= &val(2.0);

			assert_eq!(points, val(1.5));
		}

		#[test]
		#[should_panic(expected = "value is not finite")]
		fn zero_divisor_panics() {
			let mut points = Points::ONE;

			points %= Points::ZERO;
		}
	}

	// ── `Sum for Points` Tests ───────────────────────────────────────────────
	mod sum {
		// ── Aliases ──────────────────────────────────────────────────────────
		use super::super::{assert_bits, val, Points, SAMPLES};

		// ── Tests ────────────────────────────────────────────────────────────
		#[test]
		fn matches_f64() {
			let expected: f64 = SAMPLES.iter().sum();

			assert_bits(SAMPLES.into_iter().map(val).sum(), expected);
		}

		#[test]
		fn empty_is_positive_zero() {
			// `f64` gives `-0.0` here, which is not a valid `Points`.
			assert_bits(core::iter::empty::<Points>().sum(), 0.0);
		}

		#[test]
		fn by_reference() {
			let values = [val(1.0), val(2.5), val(0.5)];

			assert_eq!(values.iter().sum::<Points>(), val(4.0));
		}

		#[test]
		#[should_panic(expected = "value is not finite")]
		fn overflow_panics() {
			let _: Points = [Points::MAX, Points::MAX].into_iter().sum();
		}
	}

	// ── `Product for Points` Tests ───────────────────────────────────────────
	mod product {
		// ── Aliases ──────────────────────────────────────────────────────────
		use super::super::{assert_bits, val, Points};

		// ── Constants ────────────────────────────────────────────────────────
		const FACTORS: [f64; 4] = [0.5, 2.5, 3.75, 100.0];

		// ── Tests ────────────────────────────────────────────────────────────
		#[test]
		fn matches_f64() {
			let expected: f64 = FACTORS.iter().product();

			assert_bits(FACTORS.into_iter().map(val).product(), expected);
		}

		#[test]
		fn empty_matches_f64() {
			let expected: f64 = core::iter::empty::<f64>().product();

			assert_bits(core::iter::empty::<Points>().product(), expected);
		}

		#[test]
		fn by_reference() {
			let values = [val(2.0), val(1.5), val(4.0)];

			assert_eq!(values.iter().product::<Points>(), val(12.0));
		}

		#[test]
		#[should_panic(expected = "value is not finite")]
		fn overflow_panics() {
			let _: Points = [Points::MAX, val(2.0)].into_iter().product();
		}
	}

	// ── `From<_> for Points` Tests ───────────────────────────────────────────
	mod from {
		// ── Aliases ──────────────────────────────────────────────────────────
		use super::super::{assert_bits, Points};

		// ── Tests ────────────────────────────────────────────────────────────
		#[test]
		fn unsigned_integers_match_f64() {
			assert_bits(Points::from(u8::MIN), f64::from(u8::MIN));
			assert_bits(Points::from(u8::MAX), f64::from(u8::MAX));
			assert_bits(Points::from(u16::MIN), f64::from(u16::MIN));
			assert_bits(Points::from(u16::MAX), f64::from(u16::MAX));
			assert_bits(Points::from(u32::MIN), f64::from(u32::MIN));
			assert_bits(Points::from(u32::MAX), f64::from(u32::MAX));
		}

		#[test]
		fn via_into() {
			let points: Points = 100_u8.into();

			assert_eq!(points.value(), 100.0);
		}
	}

	// ── `From<Points> for f64` Tests ─────────────────────────────────────────
	mod into_f64 {
		// ── Aliases ──────────────────────────────────────────────────────────
		use super::super::{val, SAMPLES};

		// ── Tests ────────────────────────────────────────────────────────────
		#[test]
		fn round_trips() {
			for x in SAMPLES {
				assert_eq!(f64::from(val(x)).to_bits(), x.to_bits(), "{x:?}");
			}
		}

		#[test]
		fn via_into() {
			let raw: f64 = val(2.5).into();

			assert_eq!(raw, 2.5);
		}
	}

	// ── `TryFrom<_> for Points` Tests ────────────────────────────────────────
	mod try_from {
		// ── Aliases ──────────────────────────────────────────────────────────
		use super::super::super::PointsError;
		use super::super::{assert_bits, Points, NEGATIVE, NON_FINITE, SAMPLES};

		// ── Tests ────────────────────────────────────────────────────────────
		#[test]
		fn f64_accepts_samples() {
			for x in SAMPLES {
				assert_bits(Points::try_from(x).unwrap(), x);
			}
		}

		#[test]
		fn f64_rejects_negative() {
			for x in NEGATIVE {
				assert_eq!(Points::try_from(x), Err(PointsError::NegativeError), "{x:?}");
			}
		}

		#[test]
		fn f64_rejects_non_finite() {
			for x in NON_FINITE {
				assert_eq!(Points::try_from(x), Err(PointsError::NonFiniteError), "{x:?}");
			}
		}

		#[test]
		fn f32_accepts_valid() {
			for x in [0.0_f32, 1.5, f32::MAX, f32::MIN_POSITIVE, f32::EPSILON] {
				assert_bits(Points::try_from(x).unwrap(), f64::from(x));
			}
		}

		#[test]
		fn f32_rejects_negative() {
			for x in [-0.0_f32, -1.5, f32::MIN] {
				assert_eq!(Points::try_from(x), Err(PointsError::NegativeError), "{x:?}");
			}
		}

		#[test]
		fn f32_rejects_non_finite() {
			for x in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
				assert_eq!(Points::try_from(x), Err(PointsError::NonFiniteError), "{x:?}");
			}
		}

		#[test]
		fn signed_integers_accept_nonnegative() {
			assert_bits(Points::try_from(0_i8).unwrap(), 0.0);
			assert_bits(Points::try_from(i8::MAX).unwrap(), f64::from(i8::MAX));
			assert_bits(Points::try_from(0_i16).unwrap(), 0.0);
			assert_bits(Points::try_from(i16::MAX).unwrap(), f64::from(i16::MAX));
			assert_bits(Points::try_from(0_i32).unwrap(), 0.0);
			assert_bits(Points::try_from(i32::MAX).unwrap(), f64::from(i32::MAX));
		}

		#[test]
		fn signed_integers_reject_negative() {
			assert_eq!(Points::try_from(-1_i8), Err(PointsError::NegativeError));
			assert_eq!(Points::try_from(i8::MIN), Err(PointsError::NegativeError));
			assert_eq!(Points::try_from(-1_i16), Err(PointsError::NegativeError));
			assert_eq!(Points::try_from(i16::MIN), Err(PointsError::NegativeError));
			assert_eq!(Points::try_from(-1_i32), Err(PointsError::NegativeError));
			assert_eq!(Points::try_from(i32::MIN), Err(PointsError::NegativeError));
		}

		#[test]
		fn via_try_into() {
			let points: Result<Points, PointsError> = 90_i32.try_into();
			let negative: Result<Points, PointsError> = (-90_i32).try_into();

			assert_eq!(points, Ok(Points::from(90_u8)));
			assert_eq!(negative, Err(PointsError::NegativeError));
		}
	}

	// ── `FromStr for Points` Tests ───────────────────────────────────────────
	mod from_str {
		// ── Aliases ──────────────────────────────────────────────────────────
		use super::super::super::{ParsePointsError, PointsError};
		use super::super::{assert_bits, Points, SAMPLES};

		// ── Tests ────────────────────────────────────────────────────────────
		#[test]
		fn matches_f64() {
			for s in ["0", "+0", "1", "1.5", "2.5e3", ".5", "5.", "+7", "1e-300", "5e-324"] {
				assert_bits(s.parse::<Points>().unwrap(), s.parse::<f64>().unwrap());
			}
		}

		#[test]
		fn round_trips_display() {
			for x in SAMPLES {
				assert_bits(x.to_string().parse::<Points>().unwrap(), x);
			}
		}

		#[test]
		fn rejects_negative() {
			for s in ["-0", "-0.0", "-1", "-2.5e3", "-5e-324", "-1e-400"] {
				assert_eq!(
					s.parse::<Points>(),
					Err(ParsePointsError::InvalidPoints(PointsError::NegativeError)),
					"{s:?}"
				);
			}
		}

		#[test]
		fn rejects_non_finite() {
			for s in ["NaN", "-NaN", "inf", "-inf", "infinity", "1e999", "-1e999"] {
				assert_eq!(
					s.parse::<Points>(),
					Err(ParsePointsError::InvalidPoints(PointsError::NonFiniteError)),
					"{s:?}"
				);
			}
		}

		#[test]
		fn rejects_invalid_like_f64() {
			for s in ["", " 1", "1 ", "abc", "1.2.3", "1e", "--1"] {
				let expected = s.parse::<f64>().unwrap_err();

				assert_eq!(
					s.parse::<Points>(),
					Err(ParsePointsError::InvalidFloat(expected)),
					"{s:?}"
				);
			}
		}
	}
}
