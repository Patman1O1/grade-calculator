// ── Modules ─────────────────────────────────────────────────────────────────
pub(crate) mod parse_points_error;
pub(crate) mod points_error;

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

	convert::{
		From,
		TryFrom
	},

	default::Default,

	fmt::{
		self,
		Debug,
		Display,
		LowerExp,
		UpperExp
	},

	hash::{
		Hash,
		Hasher
	},

	iter::{
		Iterator,
		Product,
		Sum
	},

	ops::{
		Add,
		AddAssign,
		Div,
		DivAssign,
		Mul,
		MulAssign,
		Rem,
		RemAssign,
		Sub,
		SubAssign
	},

	option::Option,

	marker::Copy,

	result::Result,

	str::FromStr
};

pub use self::{
	parse_points_error::ParsePointsError,
	points_error::PointsError
};

// ── Macros ──────────────────────────────────────────────────────────────────
/// Implements a binary operator and its compound-assignment form for every
/// owned/borrowed combination `f64` supports.
macro_rules! impl_binary_op {
	(
		$Op:ident,
		$op:ident,
		$OpAssign:ident,
		$op_assign:ident,
		$checked:ident,
		$sym:literal
	) => {
		impl $Op for Points {
			type Output = Self;

			#[inline]
			#[track_caller]
			fn $op(self, rhs: Self) -> Self {
				match self.$checked(rhs) {
					Some(val) => val,
					None => panic!(
						concat!("{}: `{:?} ", $sym, " {:?}`"),
						Points::validate($Op::$op(self.0, rhs.0)).unwrap_err(),
						self.0,
						rhs.0
					)
				}
			}
		}

		impl $Op<&Points> for Points {
			type Output = Points;

			#[inline]
			#[track_caller]
			fn $op(self, rhs: &Points) -> Points { $Op::$op(self, *rhs) }
		}

		impl $Op<Points> for &Points {
			type Output = Points;

			#[inline]
			#[track_caller]
			fn $op(self, rhs: Points) -> Points { $Op::$op(*self, rhs) }
		}

		impl $Op<&Points> for &Points {
			type Output = Points;

			#[inline]
			#[track_caller]
			fn $op(self, rhs: &Points) -> Points { $Op::$op(*self, *rhs) }
		}

		impl $OpAssign for Points {
			#[inline]
			#[track_caller]
			fn $op_assign(&mut self, rhs: Self) {
				*self = $Op::$op(*self, rhs);
			}
		}

		impl $OpAssign<&Points> for Points {
			#[inline]
			#[track_caller]
			fn $op_assign(&mut self, rhs: &Points) {
				*self = $Op::$op(*self, *rhs);
			}
		}
	};
}

/// `f64` has a lossless `From` for these, and none of them can be non-finite
/// or negative.
macro_rules! impl_from_lossless {
	($($T:ty),*) => {$(
		impl From<$T> for Points {
			#[inline]
			fn from(val: $T) -> Self { Self(f64::from(val)) }
		}
	)*};
}

/// `f64` has a lossless `From` for these, but they can be negative.
macro_rules! impl_try_from_signed {
	($($T:ty),*) => {$(
		impl TryFrom<$T> for Points {
			type Error = PointsError;

			#[inline]
			fn try_from(val: $T) -> Result<Self, Self::Error> {
				Self::validate(f64::from(val))
			}
		}
	)*};
}

// ── `struct Points` Definition ───────────────────────────────────────────────
/// A finite, nonnegative `f64`.
///
/// `Points` behaves like `f64` in every respect but one: it can never hold NaN,
/// ±∞ or a negative value (including `-0.0`). Being finite is what makes `Eq`,
/// `Ord` and `Hash` lawful, so any operator whose `f64` result would be
/// non-finite or negative panics instead, the same way integer overflow and
/// division by zero do. The `checked_*` methods return `None` in those cases
/// rather than panicking.
#[repr(transparent)]
pub struct Points(f64);

// ── `Points` Implementation ──────────────────────────────────────────────────
impl Points {
	// ── Constants ───────────────────────────────────────────────────────────
	/// `0.0`
	pub const ZERO: Self = Self(0.0);

	/// `1.0`
	pub const ONE: Self = Self(1.0);

	/// `0.0`, the smallest `Points`.
	pub const MIN: Self = Self::ZERO;

	/// Same as [`f64::MAX`].
	pub const MAX: Self = Self(f64::MAX);

	/// Same as [`f64::EPSILON`].
	pub const EPSILON: Self = Self(f64::EPSILON);

	// ── Functions ───────────────────────────────────────────────────────────
	/// `true` if `val` can be a `Points`: finite, and not negative (`-0.0`
	/// counts as negative).
	#[must_use]
	#[inline(always)]
	pub const fn is_finite_and_nonneg(val: f64) -> bool {
		val.is_finite() && !val.is_sign_negative()
	}

	/// Returns `Some` if `val` is finite and nonnegative, otherwise `None`.
	#[must_use]
	#[inline]
	pub const fn new(val: f64) -> Option<Self> {
		if Self::is_finite_and_nonneg(val) {
			Some(Self(val))
		} else {
			None
		}
	}

	/// Like [`Points::new`], but says why `val` was rejected.
	#[inline]
	const fn validate(val: f64) -> Result<Self, PointsError> {
		if !val.is_finite() {
			Err(PointsError::NonFiniteError)
		} else if val.is_sign_negative() {
			Err(PointsError::NegativeError)
		} else {
			Ok(Self(val))
		}
	}

	/// Wraps `val` without checking that it is finite and nonnegative.
	///
	/// # Safety
	///
	/// `val` must be finite (neither NaN nor ±∞) and nonnegative (not `-0.0`
	/// either). `Eq`, `Ord` and `Hash` are only lawful for finite values, and
	/// unsafe code is allowed to rely on every `Points` being finite and
	/// nonnegative.
	#[must_use]
	#[inline]
	pub const unsafe fn new_unchecked(val: f64) -> Self {
		debug_assert!(
			Self::is_finite_and_nonneg(val),
			"Points::new_unchecked() requires a finite nonnegative value"
		);

		Self(val)
	}

	// ── Methods ─────────────────────────────────────────────────────────────
	/// Returns the wrapped `f64`.
	#[must_use]
	#[inline]
	pub const fn value(self) -> f64 { self.0 }

	/// `self + rhs`, or `None` if the result overflows to +∞.
	#[must_use]
	#[inline]
	pub const fn checked_add(self, rhs: Self) -> Option<Self> {
		Self::new(self.0 + rhs.0)
	}

	/// `self - rhs`, or `None` if the result is negative (`rhs > self`).
	#[must_use]
	#[inline]
	pub const fn checked_sub(self, rhs: Self) -> Option<Self> {
		Self::new(self.0 - rhs.0)
	}

	/// `self * rhs`, or `None` if the result overflows to +∞.
	#[must_use]
	#[inline]
	pub const fn checked_mul(self, rhs: Self) -> Option<Self> {
		Self::new(self.0 * rhs.0)
	}

	/// `self / rhs`, or `None` if `rhs` is zero or the result overflows.
	#[must_use]
	#[inline]
	pub const fn checked_div(self, rhs: Self) -> Option<Self> {
		Self::new(self.0 / rhs.0)
	}

	/// `self % rhs`, or `None` if `rhs` is zero.
	#[must_use]
	#[inline]
	pub const fn checked_rem(self, rhs: Self) -> Option<Self> {
		Self::new(self.0 % rhs.0)
	}

	/// Same as [`f64::abs`], which always returns `self` here, since a `Points`
	/// is never negative.
	#[must_use]
	#[inline]
	pub const fn abs(self) -> Self { Self(self.0.abs()) }

	/// Same as [`f64::signum`], which is always `1.0` here, since a `Points` is
	/// never negative or `-0.0`.
	#[must_use]
	#[inline]
	pub const fn signum(self) -> Self { Self(self.0.signum()) }

	/// Same as [`f64::is_sign_positive`], which is always `true` here.
	#[must_use]
	#[inline]
	pub const fn is_sign_positive(self) -> bool { self.0.is_sign_positive() }

	/// `true` if `self` is `0.0`.
	#[must_use]
	#[inline]
	pub const fn is_zero(self) -> bool { self.0 == 0.0 }

    #[must_use]
    #[inline]
    pub const fn approx_eq(self, rhs: Self) -> bool {
        (self.0 - rhs.0).abs() <= 1.0E-9
    }
}

// ── `Clone for Points` Implementation ────────────────────────────────────────
impl Clone for Points {
	// ── Methods ─────────────────────────────────────────────────────────────
	#[inline]
	fn clone(&self) -> Self { *self }
}

// ── `Copy for Points` Implementation ─────────────────────────────────────────
impl Copy for Points {}

// ── `Display for Points` Implementation ──────────────────────────────────────
impl Display for Points {
	// ── Methods ─────────────────────────────────────────────────────────────
	#[inline]
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		Display::fmt(&self.0, f)
	}
}

// ── `Debug for Points` Implementation ────────────────────────────────────────
impl Debug for Points {
	// ── Methods ─────────────────────────────────────────────────────────────
	#[inline]
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		Debug::fmt(&self.0, f)
	}
}

// ── `LowerExp for Points` Implementation ─────────────────────────────────────
impl LowerExp for Points {
	// ── Methods ─────────────────────────────────────────────────────────────
	#[inline]
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		LowerExp::fmt(&self.0, f)
	}
}

// ── `UpperExp for Points` Implementation ─────────────────────────────────────
impl UpperExp for Points {
	// ── Methods ─────────────────────────────────────────────────────────────
	#[inline]
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		UpperExp::fmt(&self.0, f)
	}
}

// ── `Default for Points` Implementation ──────────────────────────────────────
impl Default for Points {
	// ── Functions ───────────────────────────────────────────────────────────
	#[inline]
	fn default() -> Self { Self(0.0) }
}

// ── `Eq for Points` Implementation ───────────────────────────────────────────
impl Eq for Points {}

// ── `PartialEq for Points` Implementation ────────────────────────────────────
impl PartialEq for Points {
	// ── Methods ─────────────────────────────────────────────────────────────
	#[inline]
	fn eq(&self, other: &Self) -> bool { self.0 == other.0 }
}

// ── `Hash for Points` Implementation ─────────────────────────────────────────
impl Hash for Points {
	// ── Methods ─────────────────────────────────────────────────────────────
	#[inline]
	fn hash<H: Hasher>(&self, state: &mut H) {
		let bits = if self.0 == 0.0 { 0 } else { self.0.to_bits() };

		bits.hash(state);
	}
}

impl PartialOrd for Points {
	// ── Methods ─────────────────────────────────────────────────────────────
	#[inline]
	fn partial_cmp(&self, rhs: &Self) -> Option<Ordering> {
		Some(self.cmp(rhs))
	}

	#[inline]
	fn lt(&self, rhs: &Self) -> bool { self.0 < rhs.0 }

	#[inline]
	fn le(&self, rhs: &Self) -> bool { self.0 <= rhs.0 }

	#[inline]
	fn gt(&self, rhs: &Self) -> bool { self.0 > rhs.0 }

	#[inline]
	fn ge(&self, rhs: &Self) -> bool { self.0 >= rhs.0 }
}

impl Ord for Points {
	// ── Methods ─────────────────────────────────────────────────────────────
	#[inline]
	fn cmp(&self, rhs: &Self) -> Ordering {
		if self.0 < rhs.0 {
			Ordering::Less
		} else if self.0 > rhs.0 {
			Ordering::Greater
		} else {
			Ordering::Equal
		}
	}
}

// ── Binary Operator Implementations ─────────────────────────────────────────
impl_binary_op!(Add, add, AddAssign, add_assign, checked_add, "+");
impl_binary_op!(Sub, sub, SubAssign, sub_assign, checked_sub, "-");
impl_binary_op!(Mul, mul, MulAssign, mul_assign, checked_mul, "*");
impl_binary_op!(Div, div, DivAssign, div_assign, checked_div, "/");
impl_binary_op!(Rem, rem, RemAssign, rem_assign, checked_rem, "%");

// ── `Sum for Points` Implementation ──────────────────────────────────────────
impl Sum for Points {
	// ── Functions ───────────────────────────────────────────────────────────
	/// Panics if a partial sum overflows. Unlike `f64`, an empty sum is `0.0`,
	/// since `-0.0` is not a valid `Points`.
	#[inline]
	#[track_caller]
	fn sum<I: Iterator<Item = Self>>(iter: I) -> Self {
		iter.fold(Self::ZERO, Add::add)
	}
}

// ── `Sum<&'a Points> for Points` Implementation ───────────────────────────────
impl<'a> Sum<&'a Points> for Points {
	// ── Functions ───────────────────────────────────────────────────────────
	#[inline]
	#[track_caller]
	fn sum<I: Iterator<Item = &'a Self>>(iter: I) -> Self {
		iter.copied().sum()
	}
}

// ── `Product for Points` Implementation ──────────────────────────────────────
impl Product for Points {
	// ── Functions ───────────────────────────────────────────────────────────
	/// Panics if a partial product overflows. An empty product is `1.0`.
	#[inline]
	#[track_caller]
	fn product<I: Iterator<Item = Self>>(iter: I) -> Self {
		iter.fold(Self::ONE, Mul::mul)
	}
}

// ── `Product<'a Points> for Points` Implementation ────────────────────────────
impl<'a> Product<&'a Points> for Points {
	// ── Methods ─────────────────────────────────────────────────────────────
	#[inline]
	#[track_caller]
	fn product<I: Iterator<Item = &'a Self>>(iter: I) -> Self {
		iter.copied().product()
	}
}

// ── `From` Integer Implementations ──────────────────────────────────────────
impl_from_lossless!(u8, u16, u32);

// ── `TryFrom` Integer Implementations ───────────────────────────────────────
impl_try_from_signed!(i8, i16, i32);

// ── `From<Points> for f64` Implementation ────────────────────────────────────
impl From<Points> for f64 {
	// ── Functions ───────────────────────────────────────────────────────────
	#[inline]
	fn from(val: Points) -> Self { val.0 }
}

// ── `TryFrom<f64> for Points` Implementation ─────────────────────────────────
impl TryFrom<f64> for Points {
	// ── Type Aliases ────────────────────────────────────────────────────────
	type Error = PointsError;

	// ── Functions ───────────────────────────────────────────────────────────
	#[inline]
	fn try_from(val: f64) -> Result<Self, Self::Error> {
		Self::validate(val)
	}
}

// ── `TryFrom<f32> for Points` Implementation ─────────────────────────────────
impl TryFrom<f32> for Points {
	// ── Type Aliases ────────────────────────────────────────────────────────
	type Error = PointsError;

	// ── Functions ───────────────────────────────────────────────────────────
	#[inline]
	fn try_from(val: f32) -> Result<Self, Self::Error> {
		Self::validate(f64::from(val))
	}
}

// ── `FromStr for Points` Implementation ───────────────────────────────────────
impl FromStr for Points {
	// ── Type Aliases ────────────────────────────────────────────────────────
	type Err = ParsePointsError;

	// ── Functions ───────────────────────────────────────────────────────────
	/// Accepts exactly what `str::parse::<f64>()` accepts, minus NaN, ±∞
	/// (including literals like `"1e999"` that round to ∞) and negatives
	/// (including `"-0"`).
	#[inline]
	fn from_str(s: &str) -> Result<Self, Self::Err> {
		let val: f64 = s.parse()?;

		Ok(Self::try_from(val)?)
	}
}

// ── Tests ───────────────────────────────────────────────────────────────────
#[cfg(test)]
mod tests;
