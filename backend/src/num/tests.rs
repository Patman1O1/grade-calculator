// ── Aliases ─────────────────────────────────────────────────────────────────
use super::binomial_coeff;

// ── `binomial_coeff()` Tests ────────────────────────────────────────────────
mod binomial_coeff {
    // ── Aliases ─────────────────────────────────────────────────────────────
    use super::binomial_coeff;

    // ── Tests ───────────────────────────────────────────────────────────────
    #[test]
    fn small() {
        assert_eq!(binomial_coeff(5, 0), 1);
        assert_eq!(binomial_coeff(5, 2), 10);
        assert_eq!(binomial_coeff(5, 5), 1);
        assert_eq!(binomial_coeff(52, 5), 2_598_960);
    }

    #[test]
    fn saturates() {
        assert_eq!(binomial_coeff(200, 100), u64::MAX);
    }
}
