// ── Aliases ─────────────────────────────────────────────────────────────────
use std::{
	clone::Clone,

	cmp::{
		Eq,
		PartialEq
	},

	convert::From,

	error::Error,

	fmt::{
		self,
		Debug,
		Display
	},

	num::ParseFloatError,

	option::Option
};

use super::PointsError;

// ── `enum ParsePointsError` Definition ──────────────────────────────────────
/// The error returned when parsing a [`Points`](super::Points) from a string
/// fails.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ParsePointsError {
	/// The string is not a valid float literal.
	InvalidFloat(ParseFloatError),

	/// The string is a valid float literal, but it is NaN, infinite, or
	/// negative.
	InvalidPoints(PointsError)
}

// ── `Display for ParsePointsError` Implementation ───────────────────────────
impl Display for ParsePointsError {
	// ── Methods ─────────────────────────────────────────────────────────────
	#[inline]
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		match self {
			Self::InvalidFloat(err) => Display::fmt(err, f),
			Self::InvalidPoints(err) => Display::fmt(err, f)
		}
	}
}

// ── `Error for ParsePointsError` Implementation ─────────────────────────────
impl Error for ParsePointsError {
	// ── Methods ─────────────────────────────────────────────────────────────
	#[inline]
	fn source(&self) -> Option<&(dyn Error + 'static)> {
		match self {
			Self::InvalidFloat(err) => Some(err),
			Self::InvalidPoints(err) => Some(err)
		}
	}
}

// ── `From<ParseFloatError> for ParsePointsError` Implementation ─────────────
impl From<ParseFloatError> for ParsePointsError {
	// ── Functions ───────────────────────────────────────────────────────────
	#[inline]
	fn from(err: ParseFloatError) -> Self { Self::InvalidFloat(err) }
}

// ── `From<PointsError> for ParsePointsError` Implementation ─────────────────
impl From<PointsError> for ParsePointsError {
	// ── Functions ───────────────────────────────────────────────────────────
	#[inline]
	fn from(err: PointsError) -> Self { Self::InvalidPoints(err) }
}

// ── Tests ───────────────────────────────────────────────────────────────────
#[cfg(test)]
mod tests;
