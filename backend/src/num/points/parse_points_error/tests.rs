// ── Aliases ──────────────────────────────────────────────────────────────────
use super::{ParsePointsError, PointsError};
use std::num::ParseFloatError;

// ── Functions ────────────────────────────────────────────────────────────────
/// A real `ParseFloatError` for an invalid literal; it has no public
/// constructor.
fn float_err() -> ParseFloatError {
	"abc".parse::<f64>().unwrap_err()
}

/// A real `ParseFloatError` for an empty string.
fn empty_err() -> ParseFloatError {
	"".parse::<f64>().unwrap_err()
}

/// One of each kind of `ParsePointsError`.
fn samples() -> [ParsePointsError; 4] {
	[
		ParsePointsError::InvalidFloat(float_err()),
		ParsePointsError::InvalidFloat(empty_err()),
		ParsePointsError::InvalidPoints(PointsError::NegativeError),
		ParsePointsError::InvalidPoints(PointsError::NonFiniteError)
	]
}

// ── Trait Tests ──────────────────────────────────────────────────────────────
mod traits {
	// ── `Clone for ParsePointsError` Tests ───────────────────────────────────
	mod clone {
		// ── Aliases ──────────────────────────────────────────────────────────
		use super::super::samples;

		// ── Tests ────────────────────────────────────────────────────────────
		#[test]
		fn preserves_variant() {
			for err in samples() {
				assert_eq!(Clone::clone(&err), err);
			}
		}
	}

	// ── `PartialEq for ParsePointsError` Tests ───────────────────────────────
	mod partial_eq {
		// ── Aliases ──────────────────────────────────────────────────────────
		use super::super::{empty_err, float_err, samples, ParsePointsError, PointsError};

		// ── Tests ────────────────────────────────────────────────────────────
		#[test]
		fn same_variant() {
			assert_eq!(
				ParsePointsError::InvalidFloat(float_err()),
				ParsePointsError::InvalidFloat(float_err())
			);
			assert_eq!(
				ParsePointsError::InvalidPoints(PointsError::NegativeError),
				ParsePointsError::InvalidPoints(PointsError::NegativeError)
			);
		}

		#[test]
		fn different_variant() {
			assert_ne!(
				ParsePointsError::InvalidFloat(float_err()),
				ParsePointsError::InvalidPoints(PointsError::NonFiniteError)
			);
		}

		#[test]
		fn compares_inner_float_error() {
			assert_ne!(
				ParsePointsError::InvalidFloat(empty_err()),
				ParsePointsError::InvalidFloat(float_err())
			);
		}

		#[test]
		fn compares_inner_points_error() {
			assert_ne!(
				ParsePointsError::InvalidPoints(PointsError::NegativeError),
				ParsePointsError::InvalidPoints(PointsError::NonFiniteError)
			);
		}

		#[test]
		fn only_equal_to_itself() {
			let samples = samples();

			for (i, a) in samples.iter().enumerate() {
				for (j, b) in samples.iter().enumerate() {
					assert_eq!(a == b, i == j, "{a:?} vs {b:?}");
				}
			}
		}
	}

	// ── `Eq for ParsePointsError` Tests ──────────────────────────────────────
	mod eq {
		// ── Aliases ──────────────────────────────────────────────────────────
		use super::super::{samples, ParsePointsError};

		// ── Functions ────────────────────────────────────────────────────────
		const fn assert_eq_impl<T: Eq>() {}

		// ── Tests ────────────────────────────────────────────────────────────
		#[test]
		fn implements_eq() {
			assert_eq_impl::<ParsePointsError>();
		}

		#[test]
		fn reflexive() {
			for err in samples() {
				assert_eq!(err, err.clone());
			}
		}
	}

	// ── `Display for ParsePointsError` Tests ─────────────────────────────────
	mod display {
		// ── Aliases ──────────────────────────────────────────────────────────
		use super::super::{empty_err, float_err, ParsePointsError, PointsError};

		// ── Tests ────────────────────────────────────────────────────────────
		#[test]
		fn invalid_float_matches_parse_float_error() {
			for err in [float_err(), empty_err()] {
				assert_eq!(ParsePointsError::InvalidFloat(err.clone()).to_string(), err.to_string());
			}
		}

		#[test]
		fn invalid_points_matches_points_error() {
			for err in [PointsError::NegativeError, PointsError::NonFiniteError] {
				assert_eq!(ParsePointsError::InvalidPoints(err).to_string(), err.to_string());
			}
		}

		#[test]
		fn messages() {
			assert_eq!(
				ParsePointsError::InvalidPoints(PointsError::NegativeError).to_string(),
				"value is negative"
			);
			assert_eq!(
				ParsePointsError::InvalidPoints(PointsError::NonFiniteError).to_string(),
				"value is not finite"
			);
		}

		#[test]
		fn inline_argument() {
			let err = ParsePointsError::InvalidPoints(PointsError::NegativeError);

			assert_eq!(format!("error: {err}"), "error: value is negative");
		}
	}

	// ── `Debug for ParsePointsError` Tests ───────────────────────────────────
	mod debug {
		// ── Aliases ──────────────────────────────────────────────────────────
		use super::super::{float_err, ParsePointsError, PointsError};

		// ── Tests ────────────────────────────────────────────────────────────
		#[test]
		fn invalid_float_wraps_inner() {
			assert_eq!(
				format!("{:?}", ParsePointsError::InvalidFloat(float_err())),
				format!("InvalidFloat({:?})", float_err())
			);
		}

		#[test]
		fn invalid_points_wraps_inner() {
			assert_eq!(
				format!("{:?}", ParsePointsError::InvalidPoints(PointsError::NegativeError)),
				"InvalidPoints(NegativeError)"
			);
			assert_eq!(
				format!("{:?}", ParsePointsError::InvalidPoints(PointsError::NonFiniteError)),
				"InvalidPoints(NonFiniteError)"
			);
		}

		#[test]
		fn inside_result() {
			let result: Result<(), ParsePointsError> =
				Err(ParsePointsError::InvalidPoints(PointsError::NonFiniteError));

			assert_eq!(format!("{result:?}"), "Err(InvalidPoints(NonFiniteError))");
		}
	}

	// ── `Error for ParsePointsError` Tests ───────────────────────────────────
	mod error {
		// ── Aliases ──────────────────────────────────────────────────────────
		use super::super::{float_err, samples, ParsePointsError, PointsError};
		use std::{error::Error, num::ParseFloatError};

		// ── Tests ────────────────────────────────────────────────────────────
		#[test]
		fn invalid_float_source_is_parse_float_error() {
			let err = ParsePointsError::InvalidFloat(float_err());
			let source = err.source().expect("InvalidFloat has a source");

			assert_eq!(source.downcast_ref::<ParseFloatError>(), Some(&float_err()));
		}

		#[test]
		fn invalid_points_source_is_points_error() {
			for inner in [PointsError::NegativeError, PointsError::NonFiniteError] {
				let err = ParsePointsError::InvalidPoints(inner);
				let source = err.source().expect("InvalidPoints has a source");

				assert_eq!(source.downcast_ref::<PointsError>(), Some(&inner));
			}
		}

		#[test]
		fn boxes_as_dyn_error() {
			for err in samples() {
				let boxed: Box<dyn Error> = Box::new(err.clone());

				assert_eq!(boxed.to_string(), err.to_string());
			}
		}
	}

	// ── `From<_> for ParsePointsError` Tests ─────────────────────────────────
	mod from {
		// ── Aliases ──────────────────────────────────────────────────────────
		use super::super::{float_err, ParsePointsError, PointsError};

		// ── Tests ────────────────────────────────────────────────────────────
		#[test]
		fn parse_float_error() {
			assert_eq!(
				ParsePointsError::from(float_err()),
				ParsePointsError::InvalidFloat(float_err())
			);
		}

		#[test]
		fn points_error() {
			for err in [PointsError::NegativeError, PointsError::NonFiniteError] {
				assert_eq!(ParsePointsError::from(err), ParsePointsError::InvalidPoints(err));
			}
		}

		#[test]
		fn works_with_question_mark() {
			fn parse(s: &str) -> Result<f64, ParsePointsError> {
				Ok(s.parse::<f64>()?)
			}

			fn reject(err: PointsError) -> Result<(), ParsePointsError> {
				Err(err)?
			}

			assert_eq!(parse("abc"), Err(ParsePointsError::InvalidFloat(float_err())));
			assert_eq!(
				reject(PointsError::NegativeError),
				Err(ParsePointsError::InvalidPoints(PointsError::NegativeError))
			);
			assert_eq!(
				reject(PointsError::NonFiniteError),
				Err(ParsePointsError::InvalidPoints(PointsError::NonFiniteError))
			);
		}
	}
}
