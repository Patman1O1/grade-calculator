// ── Aliases ─────────────────────────────────────────────────────────────────
use std::{
	clone::Clone,

	cmp::{
		Eq,
		PartialEq
	},

	error::Error,

	fmt::{
		self,
		Debug,
		Display
	},

	hash::Hash,

	marker::Copy
};

// ── `enum PointsError` Definition ───────────────────────────────────────────
/// The error returned when converting a number that is negative or not finite
/// into a [`Points`](super::Points).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum PointsError {
	/// The number is finite but negative (including `-0.0`).
	NegativeError,

	/// The number is NaN or ±∞.
	NonFiniteError
}

// ── `Display for PointsError` Implementation ────────────────────────────────
impl Display for PointsError {
	// ── Methods ─────────────────────────────────────────────────────────────
	#[inline]
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		match self {
			Self::NonFiniteError => f.write_str("value is not finite"),
			Self::NegativeError => f.write_str("value is negative")
		}
	}
}

// ── `Error for PointsError` Implementation ──────────────────────────────────
impl Error for PointsError {}

// ── Tests ───────────────────────────────────────────────────────────────────
#[cfg(test)]
mod tests;
