// ── Aliases ──────────────────────────────────────────────────────────────────
use super::Score;
use crate::num::points::Points;

// ── Constants ────────────────────────────────────────────────────────────────
/// Valid `(earned, total)` pairs: zero earned, partial, full, extra credit,
/// fractions, and pairs with the same percentage but different points.
const SAMPLES: [(f64, f64); 12] = [
	(0.0, 10.0),
	(5.0, 10.0),
	(0.5, 1.0),
	(10.0, 10.0),
	(12.0, 10.0),
	(45.0, 50.0),
	(9.0, 10.0),
	(1.0, 3.0),
	(2.0, 6.0),
	(7.0, 8.0),
	(0.0, 5e-324),
	(5e-324, 1.0)
];

// ── Functions ────────────────────────────────────────────────────────────────
/// Shorthand for a `Points` known to be valid.
fn pts(x: f64) -> Points {
	Points::new(x).unwrap()
}

/// Shorthand for a `Score` known to be valid.
fn score(earned: f64, total: f64) -> Score {
	Score::new(pts(earned), pts(total)).unwrap()
}

/// Every sample as a `Score`.
fn samples() -> [Score; SAMPLES.len()] {
	SAMPLES.map(|(earned, total)| score(earned, total))
}

/// Asserts that `actual` holds exactly `expected`, down to the sign of zero.
#[track_caller]
fn assert_bits(actual: f64, expected: f64) {
	assert_eq!(actual.to_bits(), expected.to_bits(), "{actual:?} is not {expected:?}");
}

/// Asserts that `score` holds exactly `earned` and `total` points.
///
/// `==` compares percentages, so this is how to check the fields themselves.
#[track_caller]
fn assert_fields(score: Score, earned: f64, total: f64) {
	assert_bits(score.earned_points().value(), earned);
	assert_bits(score.total_points().value(), total);
}

// ── Method Tests ─────────────────────────────────────────────────────────────
mod methods {
	// ── `new()` Tests ────────────────────────────────────────────────────────
	mod new {
		// ── Aliases ──────────────────────────────────────────────────────────
		use super::super::{assert_fields, pts, Points, Score, SAMPLES};

		// ── Tests ────────────────────────────────────────────────────────────
		#[test]
		fn accepts_positive_total() {
			for (earned, total) in SAMPLES {
				let score = Score::new(pts(earned), pts(total));

				assert!(
					score.is_some(),
					"Score::new({earned:?}, {total:?}) returned None"
				);

				assert_fields(score.unwrap(), earned, total);
			}
		}

		#[test]
		fn rejects_zero_total() {
			for earned in [Points::ZERO, Points::ONE, Points::MAX] {
				assert!(
					Score::new(earned, Points::ZERO).is_none(),
					"Score::new({earned:?}, 0.0) returned Some"
				);
			}
		}

		#[test]
		fn accepts_zero_earned() {
			assert!(Score::new(Points::ZERO, Points::ONE).is_some());
		}

		#[test]
		fn accepts_extra_credit() {
			assert!(Score::new(pts(12.0), pts(10.0)).is_some());
		}

		#[test]
		fn accepts_smallest_total() {
			assert!(Score::new(Points::ZERO, pts(5e-324)).is_some());
		}

		#[test]
		fn is_const() {
			const SCORE: Option<Score> = Score::new(Points::ONE, Points::ONE);
			const ZERO_TOTAL: Option<Score> = Score::new(
				Points::ONE,
				Points::ZERO
			);

			assert!(SCORE.is_some());
			assert!(ZERO_TOTAL.is_none());
		}
	}

	// ── `new_unchecked()` Tests ──────────────────────────────────────────────
	mod new_unchecked {
		// ── Aliases ──────────────────────────────────────────────────────────
		use super::super::{assert_fields, pts, Points, Score, SAMPLES};

		// ── Tests ────────────────────────────────────────────────────────────
		#[test]
		fn wraps_samples() {
			for (earned, total) in SAMPLES {
				// SAFETY: every sample has a positive total.
				let score = unsafe {
					Score::new_unchecked(pts(earned), pts(total))
				};

				assert_fields(score, earned, total);
			}
		}

		#[test]
		fn matches_new() {
			for (earned, total) in SAMPLES {
				// SAFETY: every sample has a positive total.
				let unchecked = unsafe {
					Score::new_unchecked(pts(earned), pts(total))
				};
				let checked = Score::new(pts(earned), pts(total)).unwrap();

				assert_fields(
					unchecked,
					checked.earned_points().value(),
					checked.total_points().value()
				);
			}
		}

		#[test]
		fn is_const() {
			// SAFETY: `1.0` is positive.
			const SCORE: Score = unsafe {
				Score::new_unchecked(Points::ZERO, Points::ONE)
			};

			assert_eq!(SCORE.total_points(), Points::ONE);
		}

		#[test]
		#[cfg(debug_assertions)]
		#[should_panic(expected = "requires a positive total")]
		fn debug_rejects_zero_total() {
			// SAFETY: deliberately violated; the debug assertion catches it.
			let _ = unsafe { Score::new_unchecked(Points::ONE, Points::ZERO) };
		}
	}

	// ── `earned_points()` Tests ──────────────────────────────────────────────
	mod earned_points {
		// ── Aliases ──────────────────────────────────────────────────────────
		use super::super::{assert_bits, score, Points, Score, SAMPLES};

		// ── Tests ────────────────────────────────────────────────────────────
		#[test]
		fn returns_earned() {
			for (earned, total) in SAMPLES {
				assert_bits(score(earned, total).earned_points().value(), earned);
			}
		}

		#[test]
		fn is_const() {
			const EARNED: Points = Score::new(
				Points::ZERO,
				Points::ONE
			).unwrap().earned_points();

			assert_eq!(EARNED, Points::ZERO);
		}
	}

	// ── `total_points()` Tests ───────────────────────────────────────────────
	mod total_points {
		// ── Aliases ──────────────────────────────────────────────────────────
		use super::super::{assert_bits, samples, score, Points, Score, SAMPLES};

		// ── Tests ────────────────────────────────────────────────────────────
		#[test]
		fn returns_total() {
			for (earned, total) in SAMPLES {
				assert_bits(score(earned, total).total_points().value(), total);
			}
		}

		#[test]
		fn always_positive() {
			for score in samples() {
				assert!(score.total_points().value() > 0.0, "{score:?}");
			}
		}

		#[test]
		fn is_const() {
			const TOTAL: Points = Score::new(
				Points::ZERO,
				Points::ONE
			).unwrap().total_points();

			assert_eq!(TOTAL, Points::ONE);
		}
	}

	// ── `as_decimal()` Tests ─────────────────────────────────────────────────
	mod as_decimal {
		// ── Aliases ──────────────────────────────────────────────────────────
		use super::super::{assert_bits, samples, score, Points, Score, SAMPLES};

		// ── Tests ────────────────────────────────────────────────────────────
		#[test]
		fn matches_f64() {
			for (earned, total) in SAMPLES {
				assert_bits(score(earned, total).as_decimal(), earned / total);
			}
		}

		#[test]
		fn examples() {
			assert_eq!(score(0.0, 10.0).as_decimal(), 0.0);
			assert_eq!(score(5.0, 10.0).as_decimal(), 0.5);
			assert_eq!(score(45.0, 50.0).as_decimal(), 0.9);
			assert_eq!(score(10.0, 10.0).as_decimal(), 1.0);
			assert_eq!(score(12.0, 10.0).as_decimal(), 1.2);
		}

		#[test]
		fn finite_for_every_sample() {
			for score in samples() {
				assert!(score.as_decimal().is_finite(), "{score:?}");
			}
		}

		#[test]
		fn never_negative() {
			for score in samples() {
				assert!(!score.as_decimal().is_sign_negative(), "{score:?}");
			}
		}

		#[test]
		fn zero_earned_is_positive_zero() {
			assert_bits(score(0.0, 10.0).as_decimal(), 0.0);
		}

		#[test]
		fn huge_ratio_is_infinite() {
			assert_eq!(score(f64::MAX, 0.5).as_decimal(), f64::INFINITY);
		}

		#[test]
		fn is_const() {
			const DECIMAL: f64 = Score::new(
				Points::ONE,
				Points::ONE
			).unwrap().as_decimal();

			assert_eq!(DECIMAL, 1.0);
		}
	}

	// ── `as_percent()` Tests ─────────────────────────────────────────────────
	mod as_percent {
		// ── Aliases ──────────────────────────────────────────────────────────
		use super::super::{assert_bits, samples, score, Points, Score};

		// ── Tests ────────────────────────────────────────────────────────────
		#[test]
		fn is_decimal_times_100() {
			for score in samples() {
				assert_bits(score.as_percent(), score.as_decimal() * 100.0);
			}
		}

		#[test]
		fn examples() {
			assert_eq!(score(0.0, 10.0).as_percent(), 0.0);
			assert_eq!(score(1.0, 2.0).as_percent(), 50.0);
			assert_eq!(score(3.0, 4.0).as_percent(), 75.0);
			assert_eq!(score(7.0, 8.0).as_percent(), 87.5);
			assert_eq!(score(45.0, 50.0).as_percent(), 90.0);
			assert_eq!(score(10.0, 10.0).as_percent(), 100.0);
			assert_eq!(score(12.0, 10.0).as_percent(), 120.0);
		}

		#[test]
		fn repeating_fraction() {
			assert!(
				(score(1.0, 3.0).as_percent() - 100.0 / 3.0).abs() < 1e-12
			);
		}

		#[test]
		fn is_const() {
			const PERCENT: f64 = Score::new(
				Points::ONE,
				Points::ONE
			).unwrap().as_percent();

			assert_eq!(PERCENT, 100.0);
		}
	}
}

// ── Trait Tests ──────────────────────────────────────────────────────────────
mod traits {
	// ── `Clone for Score` Tests ──────────────────────────────────────────────
	mod clone {
		// ── Aliases ──────────────────────────────────────────────────────────
		use super::super::{assert_fields, samples};

		// ── Tests ────────────────────────────────────────────────────────────
		#[test]
		fn preserves_fields() {
			for score in samples() {
				assert_fields(
					Clone::clone(&score),
					score.earned_points().value(),
					score.total_points().value()
				);
			}
		}
	}

	// ── `Copy for Score` Tests ───────────────────────────────────────────────
	mod copy {
		// ── Aliases ──────────────────────────────────────────────────────────
		use super::super::{assert_fields, score, Score};

		// ── Functions ────────────────────────────────────────────────────────
		const fn assert_copy<T: Copy>() {}

		// ── Tests ────────────────────────────────────────────────────────────
		#[test]
		fn implements_copy() {
			assert_copy::<Score>();
		}

		#[test]
		fn usable_after_move() {
			let score = score(45.0, 50.0);
			let moved = score;

			assert_fields(score, 45.0, 50.0);
			assert_fields(moved, 45.0, 50.0);
		}

		#[test]
		fn methods_take_self_by_value() {
			let score = score(45.0, 50.0);

			let _ = score.earned_points();
			let _ = score.total_points();
			let _ = score.as_decimal();
			let _ = score.as_percent();

			assert_eq!(score.as_percent(), 90.0);
		}
	}

	// ── `Debug for Score` Tests ──────────────────────────────────────────────
	mod debug {
		// ── Aliases ──────────────────────────────────────────────────────────
		use super::super::score;

		// ── Tests ────────────────────────────────────────────────────────────
		#[test]
		fn fields() {
			assert_eq!(
				format!("{:?}", score(45.0, 50.0)),
				"Score { earned_points: 45.0, total_points: 50.0 }"
			);
		}

		#[test]
		fn alternate() {
			assert_eq!(
				format!("{:#?}", score(0.5, 1.0)),
				"Score {\n    earned_points: 0.5,\n    total_points: 1.0,\n}"
			);
		}

		#[test]
		fn inside_option() {
			assert_eq!(
				format!("{:?}", Some(score(1.0, 2.0))),
				"Some(Score { earned_points: 1.0, total_points: 2.0 })"
			);
		}

		#[test]
		fn equal_scores_keep_their_points() {
			// `9/10 == 45/50`, but `Debug` still shows the points.
			assert_ne!(
				format!("{:?}", score(9.0, 10.0)),
				format!("{:?}", score(45.0, 50.0))
			);
		}
	}

	// ── `Display for Score` Tests ────────────────────────────────────────────
	mod display {
		// ── Aliases ──────────────────────────────────────────────────────────
		use super::super::{samples, score};

		// ── Tests ────────────────────────────────────────────────────────────
		#[test]
		fn earned_over_total() {
			assert_eq!(score(45.0, 50.0).to_string(), "45/50");
			assert_eq!(score(0.0, 10.0).to_string(), "0/10");
			assert_eq!(score(12.0, 10.0).to_string(), "12/10");
			assert_eq!(score(0.5, 1.0).to_string(), "0.5/1");
		}

		#[test]
		fn matches_points_display() {
			for score in samples() {
				assert_eq!(
					score.to_string(),
					format!("{}/{}", score.earned_points(), score.total_points())
				);
			}
		}

		#[test]
		fn inline_argument() {
			let score = score(9.0, 10.0);

			assert_eq!(format!("Quiz 1: {score}"), "Quiz 1: 9/10");
		}

		#[test]
		fn equal_scores_keep_their_points() {
			// `9/10 == 45/50`, but `Display` still shows the points.
			assert_eq!(score(9.0, 10.0).to_string(), "9/10");
			assert_eq!(score(45.0, 50.0).to_string(), "45/50");
		}
	}

	// ── `PartialEq for Score` Tests ──────────────────────────────────────────
	mod partial_eq {
		// ── `PartialEq::eq()` Tests ──────────────────────────────────────────
		mod eq {
			// ── Aliases ──────────────────────────────────────────────────────
			use super::super::super::{samples, score};

			// ── Tests ────────────────────────────────────────────────────────
			#[test]
			fn compares_percent() {
				for a in samples() {
					for b in samples() {
						assert_eq!(
							a == b,
							a.as_decimal() == b.as_decimal(),
							"{a:?} vs {b:?}"
						);
					}
				}
			}

			#[test]
			fn same_fields() {
				assert_eq!(score(45.0, 50.0), score(45.0, 50.0));
			}

			#[test]
			fn different_earned() {
				assert_ne!(score(45.0, 50.0), score(40.0, 50.0));
			}

			#[test]
			fn different_total() {
				assert_ne!(score(45.0, 50.0), score(45.0, 60.0));
			}

			#[test]
			fn same_percent_is_equal() {
				assert_eq!(score(1.0, 2.0), score(2.0, 4.0));
				assert_eq!(score(1.0, 3.0), score(2.0, 6.0));
				assert_eq!(score(9.0, 10.0), score(45.0, 50.0));
				assert_eq!(score(5.0, 10.0), score(0.5, 1.0));
			}

			#[test]
			fn zero_earned_is_equal_for_any_total() {
				assert_eq!(score(0.0, 10.0), score(0.0, 5e-324));
				assert_eq!(score(0.0, 1.0), score(0.0, f64::MAX));
			}

			#[test]
			fn symmetric() {
				for a in samples() {
					for b in samples() {
						assert_eq!(a == b, b == a, "{a:?} vs {b:?}");
					}
				}
			}
		}

		// ── `PartialEq::ne()` Tests ──────────────────────────────────────────
		mod ne {
			// ── Aliases ──────────────────────────────────────────────────────
			use super::super::super::samples;

			// ── Tests ────────────────────────────────────────────────────────
			#[test]
			fn is_not_eq() {
				for a in samples() {
					for b in samples() {
						assert_eq!(a != b, !(a == b), "{a:?} vs {b:?}");
					}
				}
			}
		}
	}

	// ── `Eq for Score` Tests ─────────────────────────────────────────────────
	mod eq {
		// ── Aliases ──────────────────────────────────────────────────────────
		use super::super::{samples, Score};

		// ── Functions ────────────────────────────────────────────────────────
		const fn assert_eq_impl<T: Eq>() {}

		// ── Tests ────────────────────────────────────────────────────────────
		#[test]
		fn implements_eq() {
			assert_eq_impl::<Score>();
		}

		#[test]
		fn reflexive() {
			for score in samples() {
				assert_eq!(score, score);
			}
		}

		#[test]
		fn transitive() {
			for a in samples() {
				for b in samples() {
					for c in samples() {
						if a == b && b == c {
							assert_eq!(a, c, "{a:?} == {b:?} == {c:?}");
						}
					}
				}
			}
		}
	}

	// ── `PartialOrd for Score` Tests ─────────────────────────────────────────
	mod partial_ord {
		// ── Aliases ──────────────────────────────────────────────────────────
		use super::super::{samples, score};
		use core::cmp::Ordering;

		// ── Tests ────────────────────────────────────────────────────────────
		#[test]
		fn matches_cmp() {
			for a in samples() {
				for b in samples() {
					assert_eq!(
						a.partial_cmp(&b),
						Some(a.cmp(&b)),
						"{a:?} vs {b:?}"
					);
				}
			}
		}

		#[test]
		fn operators_match_cmp() {
			for a in samples() {
				for b in samples() {
					let ordering = a.cmp(&b);

					assert_eq!(
						a < b,
						ordering == Ordering::Less,
						"{a:?} < {b:?}"
					);

					assert_eq!(
						a <= b,
						ordering != Ordering::Greater,
						"{a:?} <= {b:?}"
					);

					assert_eq!(
						a > b,
						ordering == Ordering::Greater,
						"{a:?} > {b:?}"
					);

					assert_eq!(
						a >= b,
						ordering != Ordering::Less,
						"{a:?} >= {b:?}"
					);
				}
			}
		}

		#[test]
		fn examples() {
			assert!(score(40.0, 50.0) < score(45.0, 50.0));
			assert!(score(9.0, 10.0) > score(8.0, 10.0));
			assert!(score(12.0, 10.0) > score(10.0, 10.0));
			assert!(score(9.0, 10.0) <= score(45.0, 50.0));
			assert!(score(9.0, 10.0) >= score(45.0, 50.0));
		}
	}

	// ── `Ord for Score` Tests ────────────────────────────────────────────────
	mod ord {
		// ── Aliases ──────────────────────────────────────────────────────────
		use super::super::{samples, score, Score};
		use core::cmp::Ordering;
		use std::collections::BTreeSet;

		// ── Functions ────────────────────────────────────────────────────────
		const fn assert_ord<T: Ord>() {}

		// ── Tests ────────────────────────────────────────────────────────────
		#[test]
		fn implements_ord() {
			assert_ord::<Score>();
		}

		#[test]
		fn matches_f64() {
			for a in samples() {
				for b in samples() {
					assert_eq!(
						Some(a.cmp(&b)),
						a.as_decimal().partial_cmp(&b.as_decimal()),
						"{a:?} vs {b:?}"
					);
				}
			}
		}

		#[test]
		fn different_totals() {
			assert_eq!(
				score(9.0, 10.0).cmp(&score(40.0, 50.0)),
				Ordering::Greater
			);
			assert_eq!(score(1.0, 3.0).cmp(&score(1.0, 2.0)), Ordering::Less);
		}

		#[test]
		fn same_percent_is_equal() {
			assert_eq!(score(1.0, 2.0).cmp(&score(2.0, 4.0)), Ordering::Equal);
			assert_eq!(score(9.0, 10.0).cmp(&score(45.0, 50.0)), Ordering::Equal);
		}

		#[test]
		fn consistent_with_eq() {
			for a in samples() {
				for b in samples() {
					assert_eq!(
						a.cmp(&b) == Ordering::Equal,
						a == b,
						"{a:?} vs {b:?}"
					);
				}
			}
		}

		#[test]
		fn antisymmetric() {
			for a in samples() {
				for b in samples() {
					assert_eq!(a.cmp(&b), b.cmp(&a).reverse(), "{a:?} vs {b:?}");
				}
			}
		}

		#[test]
		fn transitive() {
			for a in samples() {
				for b in samples() {
					for c in samples() {
						if a < b && b < c {
							assert!(a < c, "{a:?} < {b:?} < {c:?}");
						}

						if a == b && b == c {
							assert_eq!(a.cmp(&c), Ordering::Equal, "{a:?} {b:?} {c:?}");
						}
					}
				}
			}
		}

		#[test]
		fn max_and_min() {
			assert_eq!(samples().into_iter().max(), Some(score(12.0, 10.0)));
			assert_eq!(
				samples().into_iter().min().map(Score::as_decimal),
				Some(0.0)
			);
		}

		#[test]
		fn sorts_by_percent() {
			let mut scores = samples();

			scores.sort();

			for pair in scores.windows(2) {
				assert!(
					pair[0].as_decimal() <= pair[1].as_decimal(),
					"{pair:?}"
				);
			}
		}

		#[test]
		fn sort_ignores_input_order() {
			let mut forward = samples();
			let mut backward = samples();

			backward.reverse();
			forward.sort();
			backward.sort();

			assert_eq!(
				forward.map(|score| score.as_decimal().to_bits()),
				backward.map(|score| score.as_decimal().to_bits())
			);
		}

		#[test]
		fn btree_set_merges_same_percent() {
			let set: BTreeSet<Score> = samples().into_iter().collect();

			// 5/10 = 0.5/1, 1/3 = 2/6, 9/10 = 45/50 and 0/10 = 0/5e-324.
			assert_eq!(set.len(), samples().len() - 4);
		}
	}
}
