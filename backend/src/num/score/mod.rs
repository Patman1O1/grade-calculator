// ── Aliases ─────────────────────────────────────────────────────────────────
use std::{
	clone::Clone,
	
	cmp::{
		Eq,
		PartialEq,
        PartialOrd,
        Ord,
        Ordering
	},
	
	fmt::{
		self,
		Debug,
		Display
	},
	
	marker::Copy
};

use crate::{
    num::points::Points
};

// ── `struct Score` Definition ───────────────────────────────────────────────
pub struct Score {
    earned_points: Points,
    total_points: Points
}

// ── `Score` Implementation ──────────────────────────────────────────────────
impl Score {
    // ── Functions ───────────────────────────────────────────────────────────
    #[must_use]
    #[inline]
    pub const fn new(
        earned_points: Points,
        total_points: Points
    ) -> Option<Self> {
        if total_points.value() > 0.0 {
            Some(Self { earned_points, total_points })
        } else {
            None
        }
    }

    /// # Safety
    /// `total_points` must be positive.
    #[must_use]
    #[inline]
    pub const unsafe fn new_unchecked(
        earned_points: Points,
        total_points: Points
    ) -> Self {
        debug_assert!(
            total_points.value() > 0.0,
            "Score::new_unchecked() requires a positive total"
        );
        Self { earned_points, total_points }
    }

    // ── Methods ─────────────────────────────────────────────────────────────
    #[must_use]
    #[inline]
    pub const fn earned_points(self) -> Points { self.earned_points }

    #[must_use]
    #[inline]
    pub const fn total_points(self) -> Points { self.total_points }

    #[must_use]
    #[inline]
    pub const fn as_decimal(self) -> f64 {
        self.earned_points.value() / self.total_points.value()
    }

    #[must_use]
    #[inline]
    pub const fn as_percent(self) -> f64 { self.as_decimal() * 100.0 }
}

// ── `Clone for Score` Implementation ────────────────────────────────────────
impl Clone for Score {
    // ── Methods ─────────────────────────────────────────────────────────────
    #[inline]
    fn clone(&self) -> Self { *self }
}

// ── `Copy for Score` Implementation ─────────────────────────────────────────
impl Copy for Score {}

// ── `Debug for Score` Implementation ────────────────────────────────────────
impl Debug for Score {
    // ── Methods ─────────────────────────────────────────────────────────────
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Score")
            .field("earned_points", &self.earned_points)
            .field("total_points", &self.total_points)
            .finish()
    }
}

// ── `Display for Score` Implementation ──────────────────────────────────────
impl Display for Score {
    // ── Methods ─────────────────────────────────────────────────────────────
    #[inline]
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}/{}", self.earned_points, self.total_points)
    }
}

// ── `Eq for Score` Implementation ───────────────────────────────────────────
impl Eq for Score {}

// ── `PartialEq for Score` Implementation ────────────────────────────────────
impl PartialEq for Score {
    // ── Methods ─────────────────────────────────────────────────────────────
    #[inline]
    fn eq(&self, other: &Self) -> bool {
        self.cmp(other) == Ordering::Equal
    }
}

// ── `PartialOrd for Score` Implementation ───────────────────────────────────
impl PartialOrd for Score {
    // ── Methods ─────────────────────────────────────────────────────────────
    #[inline]
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(Ord::cmp(self, other))
    }
}

// ── `Ord for Score` Implementation ──────────────────────────────────────────
impl Ord for Score {
    // ── Methods ─────────────────────────────────────────────────────────────
    fn cmp(&self, other: &Self) -> Ordering {
        let self_decimal = self.as_decimal();
        let other_decimal = other.as_decimal();

        if self_decimal > other_decimal {
            Ordering::Greater
        } else if self_decimal < other_decimal {
            Ordering::Less
        } else {
            Ordering::Equal
        }
    }
}

// ── Tests ───────────────────────────────────────────────────────────────────
#[cfg(test)]
mod tests;
