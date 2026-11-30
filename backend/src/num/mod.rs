// ── Modules ─────────────────────────────────────────────────────────────────
mod points;
mod score;

// ── Aliases ─────────────────────────────────────────────────────────────────
pub use points::{
    parse_points_error::ParsePointsError,
    points_error::PointsError,
    Points
};

pub use score::Score;

// ── Functions ───────────────────────────────────────────────────────────────
#[must_use]
pub(crate) fn binomial_coeff(n: usize, k: usize) -> u64 {
    let k = k.min(n - k);
    let mut result: u128 = 1;

    for i in 0..k {
        result = result * (n - i) as u128 / (i + 1) as u128;

        if result > u64::MAX as u128 {
            return u64::MAX;
        }
    }

    result as u64
}

// ── Tests ───────────────────────────────────────────────────────────────────
#[cfg(test)]
mod tests;
