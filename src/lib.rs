//! [![github]](https://github.com/usagi/dimension_shiftable_buffer)&ensp;[![crates-io]](https://crates.io/crates/dimension_shiftable_buffer)&ensp;[![docs-rs]](https://docs.rs/dimension_shiftable_buffer)&ensp;[![ci]](https://github.com/usagi/dimension_shiftable_buffer/actions/workflows/ci.yml)
//!
//! [github]: https://img.shields.io/badge/github-8da0cb?style=for-the-badge&labelColor=555555&logo=github
//! [crates-io]: https://img.shields.io/badge/crates.io-fc8d62?style=for-the-badge&labelColor=555555&logo=rust
//! [docs-rs]: https://img.shields.io/badge/docs.rs-66c2a5?style=for-the-badge&labelColor=555555&logo=docs.rs
//! [ci]: https://img.shields.io/github/actions/workflow/status/usagi/dimension_shiftable_buffer/ci.yml?style=for-the-badge&labelColor=555555&logo=githubactions&label=CI
//!
//! # `dimension_shiftable_buffer`
//!
//! Safe (`#![forbid(unsafe_code)]`), zero-dependency, `#![no_std]` (`alloc`) contiguous buffer whose element
//! tuple dimension `N` can be inspected, iterated, and shifted dynamically at runtime — with zero-copy bridges
//! to and from compile-time `[T; N]` slices/vectors (companion to [`vec-dimension-shift`](https://crates.io/crates/vec-dimension-shift)).
//!
//! ## Quick Start
//!
//! ```rust
//! use dimension_shiftable_buffer::DimensionShiftableBuffer;
//!
//! let mut dsb = DimensionShiftableBuffer::new(vec![0_u8, 1, 2, 3, 4, 5], 2).unwrap();
//! assert_eq!(&dsb[0], &[0, 1]);
//! assert_eq!(&dsb[2], &[4, 5]);
//!
//! // Re-interpret the same contiguous buffer as 3-dimensional records at runtime (zero reallocation):
//! dsb.shift_dimension(3).unwrap();
//! assert_eq!(dsb.len().unwrap(), 2);
//! assert_eq!(dsb.as_arrays::<3>().unwrap(), &[[0, 1, 2], [3, 4, 5]]);
//! ```

#![no_std]

extern crate alloc;

#[cfg(feature = "csv")]
use alloc::string::ToString;
use alloc::{string::String, vec::Vec};
use core::{
	fmt,
	ops::{Index, IndexMut},
	slice::{ChunksExact, ChunksExactMut},
};

/// Contiguous single-allocation buffer (`Vec<T>`) viewed and manipulated as `dimension`-sized records.
///
/// A `dimension` of `0` represents an uninitialized dimension (such as after [`Default::default`] or [`Self::clear`]);
/// calling [`Self::push`] or [`Self::push_array`] on an empty `dimension == 0` buffer automatically adopts the pushed
/// record's length, or you can set it explicitly via [`Self::set_dimension`].
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct DimensionShiftableBuffer<T> {
	entity: Vec<T>,
	dimension: usize,
}

impl<T> Default for DimensionShiftableBuffer<T> {
	fn default() -> Self {
		Self {
			entity: Vec::new(),
			dimension: 0,
		}
	}
}

/// Errors returned by [`DimensionShiftableBuffer`] operations.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DimensionShiftableBufferError {
	/// Failed to parse an element token from CSV/DSV text (`feature = "csv"`).
	FailedToParseFromCsv(String),
	/// Provided record length or compile-time `N` did not match the buffer's active `dimension`.
	DimensionRequirementMismatch {
		/// Active dimension of the buffer.
		current: usize,
		/// Requested or incoming dimension.
		desired: usize,
	},
	/// Scalar element count was not an exact multiple of `expected`.
	DimensionRequirementMismatchWithMultipleDatum {
		/// Required divisor dimension.
		expected: usize,
		/// Actual scalar element count.
		number_of_source_datum: usize,
	},
	/// Record index was out of bounds.
	OutOfRange {
		/// Upper bound (number of records, or `len - 1` on `remove`).
		limit: usize,
		/// Requested record index.
		requested: usize,
	},
	/// Attempted to `pop` or `remove` from an empty buffer.
	Empty,
	/// Buffer dimension is currently `0` (unknown/unset), or `0` was passed as a target dimension.
	DimensionUnknown,
}

impl fmt::Display for DimensionShiftableBufferError {
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		match self {
			Self::FailedToParseFromCsv(token) => write!(f, "Failed to parse from CSV: `{token}`"),
			Self::DimensionRequirementMismatch { current, desired } => {
				write!(f, "Dimension requirement was mismatched; current={current}, desired={desired}")
			}
			Self::DimensionRequirementMismatchWithMultipleDatum {
				expected,
				number_of_source_datum,
			} => write!(
				f,
				"Dimension requirement was mismatched; expected={expected}, # of source datum={number_of_source_datum}. The requirement is # of source datum % expected == 0"
			),
			Self::OutOfRange { limit, requested } => write!(f, "Out of range; limit={limit}, requested={requested}"),
			Self::Empty => f.write_str("Empty data."),
			Self::DimensionUnknown => f.write_str(
				"Could not estimate the dimension. Set a non-zero dimension via `.set_dimension(dim)` or `.shift_dimension(dim)` first.",
			),
		}
	}
}

impl core::error::Error for DimensionShiftableBufferError {}

/// Character-Separated Values (CSV / TSV / DSV) serialization and parsing extensions (`feature = "csv"`, enabled by default).
#[cfg(feature = "csv")]
pub trait Csv<T: fmt::Display + core::str::FromStr> {
	/// Parses a flat `delimiter`-separated sequence into a `dimension`-wide [`DimensionShiftableBuffer`].
	///
	/// # Errors
	///
	/// Returns [`DimensionShiftableBufferError`] if `dimension == 0`, token count is not divisible by `dimension`,
	/// or any token fails `T::from_str`.
	fn from_csv(source: &str, dimension: usize, delimiter: &str) -> Result<DimensionShiftableBuffer<T>, DimensionShiftableBufferError>;

	/// Parses 2D row/column DSV text (inverting [`Csv::to_csv_dimensional`]), inferring `dimension` from the first non-empty row.
	///
	/// # Errors
	///
	/// Returns [`DimensionShiftableBufferError`] if rows have inconsistent column counts, no non-empty rows exist,
	/// or any token fails `T::from_str`.
	fn from_csv_dimensional(
		source: &str,
		element_delimiter: &str,
		dimension_delimiter: &str,
	) -> Result<DimensionShiftableBuffer<T>, DimensionShiftableBufferError>;

	/// Formats all scalar elements as a single `delimiter`-joined string.
	fn to_csv(&self, delimiter: &str) -> String;

	/// Formats each `dimension`-sized record joined by `element_delimiter`, ending each record with `dimension_delimiter`.
	///
	/// # Errors
	///
	/// Returns [`DimensionShiftableBufferError::DimensionUnknown`] if `dimension == 0`.
	fn to_csv_dimensional(&self, element_delimiter: &str, dimension_delimiter: &str) -> Result<String, DimensionShiftableBufferError>;
}

#[cfg(feature = "csv")]
impl<T: fmt::Display + core::str::FromStr> Csv<T> for DimensionShiftableBuffer<T> {
	fn from_csv(source: &str, dimension: usize, delimiter: &str) -> Result<Self, DimensionShiftableBufferError> {
		if dimension == 0 {
			return Err(DimensionShiftableBufferError::DimensionUnknown);
		}
		if source.is_empty() {
			return Self::new(Vec::new(), dimension);
		}

		let values: Vec<&str> = source.split(delimiter).collect();
		if !values.len().is_multiple_of(dimension) {
			return Err(DimensionShiftableBufferError::DimensionRequirementMismatchWithMultipleDatum {
				expected: dimension,
				number_of_source_datum: values.len(),
			});
		}

		let mut entity = Vec::with_capacity(values.len());
		for token in values {
			let parsed = token
				.parse::<T>()
				.map_err(|_| DimensionShiftableBufferError::FailedToParseFromCsv(String::from(token)))?;
			entity.push(parsed);
		}

		Ok(Self { entity, dimension })
	}

	fn from_csv_dimensional(
		source: &str,
		element_delimiter: &str,
		dimension_delimiter: &str,
	) -> Result<Self, DimensionShiftableBufferError> {
		let rows: Vec<&str> = source.split(dimension_delimiter).filter(|row| !row.is_empty()).collect();
		if rows.is_empty() {
			return Err(DimensionShiftableBufferError::Empty);
		}

		let mut dimension: Option<usize> = None;
		let mut entity = Vec::new();

		for row in rows {
			let cols: Vec<&str> = row.split(element_delimiter).collect();
			let expected = *dimension.get_or_insert(cols.len());
			if expected == 0 {
				return Err(DimensionShiftableBufferError::DimensionUnknown);
			}
			if cols.len() != expected {
				return Err(DimensionShiftableBufferError::DimensionRequirementMismatch {
					current: expected,
					desired: cols.len(),
				});
			}
			for token in cols {
				let parsed = token
					.parse::<T>()
					.map_err(|_| DimensionShiftableBufferError::FailedToParseFromCsv(String::from(token)))?;
				entity.push(parsed);
			}
		}

		Ok(Self {
			entity,
			dimension: dimension.unwrap_or(0),
		})
	}

	fn to_csv(&self, delimiter: &str) -> String {
		self.entity.iter().map(ToString::to_string).collect::<Vec<_>>().join(delimiter)
	}

	fn to_csv_dimensional(&self, element_delimiter: &str, dimension_delimiter: &str) -> Result<String, DimensionShiftableBufferError> {
		let mut csv = String::new();
		for record in self.chunks()? {
			let line = record.iter().map(ToString::to_string).collect::<Vec<_>>().join(element_delimiter);
			csv.push_str(&line);
			csv.push_str(dimension_delimiter);
		}
		Ok(csv)
	}
}

impl<T> DimensionShiftableBuffer<T> {
	/// Wraps `entity` as a `dimension`-wide buffer after verifying `dimension > 0` and `entity.len() % dimension == 0`.
	///
	/// # Errors
	///
	/// Returns [`DimensionShiftableBufferError::DimensionUnknown`] if `dimension == 0`, or
	/// [`DimensionShiftableBufferError::DimensionRequirementMismatchWithMultipleDatum`] if `entity.len()` is not divisible by `dimension`.
	pub fn new(entity: Vec<T>, dimension: usize) -> Result<Self, DimensionShiftableBufferError> {
		if dimension == 0 {
			return Err(DimensionShiftableBufferError::DimensionUnknown);
		}
		if !entity.len().is_multiple_of(dimension) {
			return Err(DimensionShiftableBufferError::DimensionRequirementMismatchWithMultipleDatum {
				expected: dimension,
				number_of_source_datum: entity.len(),
			});
		}
		Ok(Self { entity, dimension })
	}

	/// Creates an empty `dimension`-wide buffer pre-allocated for `record_capacity` `dimension`-element records.
	///
	/// # Errors
	///
	/// Returns [`DimensionShiftableBufferError::DimensionUnknown`] if `dimension == 0`.
	pub fn with_capacity(dimension: usize, record_capacity: usize) -> Result<Self, DimensionShiftableBufferError> {
		if dimension == 0 {
			return Err(DimensionShiftableBufferError::DimensionUnknown);
		}
		Ok(Self {
			entity: Vec::with_capacity(dimension.saturating_mul(record_capacity)),
			dimension,
		})
	}

	/// Constructs a `DimensionShiftableBuffer<T>` in `O(1)` without reallocating from `Vec<[T; N]>` (`N > 0`).
	///
	/// # Errors
	///
	/// Returns [`DimensionShiftableBufferError::DimensionUnknown`] if `N == 0`.
	pub fn from_arrays<const N: usize>(arrays: Vec<[T; N]>) -> Result<Self, DimensionShiftableBufferError> {
		if N == 0 {
			return Err(DimensionShiftableBufferError::DimensionUnknown);
		}
		Ok(Self {
			entity: arrays.into_flattened(),
			dimension: N,
		})
	}

	/// Returns the currently configured tuple dimension (`0` if unset/cleared).
	#[inline]
	#[must_use]
	pub const fn dimension(&self) -> usize {
		self.dimension
	}

	/// Returns the total number of scalar `T` elements across all records (`len * dimension`).
	#[inline]
	#[must_use]
	pub const fn scalar_len(&self) -> usize {
		self.entity.len()
	}

	/// Returns `true` if the buffer holds zero scalar elements.
	#[inline]
	#[must_use]
	pub const fn is_empty(&self) -> bool {
		self.entity.is_empty()
	}

	/// Alias for [`Self::shift_dimension`]: sets or changes the active tuple dimension when `scalar_len % new_dimension == 0`.
	///
	/// # Errors
	///
	/// Returns [`DimensionShiftableBufferError::DimensionUnknown`] if `new_dimension == 0`, or
	/// [`DimensionShiftableBufferError::DimensionRequirementMismatchWithMultipleDatum`] if `scalar_len` is not divisible by `new_dimension`.
	#[inline]
	pub fn set_dimension(&mut self, new_dimension: usize) -> Result<(), DimensionShiftableBufferError> {
		self.shift_dimension(new_dimension)
	}

	/// Shifts the active tuple dimension in `O(1)` without moving elements when `scalar_len % new_dimension == 0`.
	///
	/// # Errors
	///
	/// Returns [`DimensionShiftableBufferError::DimensionUnknown`] if `new_dimension == 0`, or
	/// [`DimensionShiftableBufferError::DimensionRequirementMismatchWithMultipleDatum`] if `scalar_len` is not divisible by `new_dimension`.
	pub fn shift_dimension(&mut self, new_dimension: usize) -> Result<(), DimensionShiftableBufferError> {
		if new_dimension == 0 {
			return Err(DimensionShiftableBufferError::DimensionUnknown);
		}
		if self.entity.len().is_multiple_of(new_dimension) {
			self.dimension = new_dimension;
			Ok(())
		} else {
			Err(DimensionShiftableBufferError::DimensionRequirementMismatchWithMultipleDatum {
				expected: new_dimension,
				number_of_source_datum: self.entity.len(),
			})
		}
	}

	/// Truncates any trailing `scalar_len % new_dimension` scalar elements and shifts to `new_dimension`.
	///
	/// # Errors
	///
	/// Returns [`DimensionShiftableBufferError::DimensionUnknown`] if `new_dimension == 0`.
	pub fn shift_dimension_truncate(&mut self, new_dimension: usize) -> Result<(), DimensionShiftableBufferError> {
		if new_dimension == 0 {
			return Err(DimensionShiftableBufferError::DimensionUnknown);
		}
		let rem = self.entity.len() % new_dimension;
		if rem != 0 {
			self.entity.truncate(self.entity.len() - rem);
		}
		self.dimension = new_dimension;
		Ok(())
	}

	/// Pads the buffer with `padding_value` **only if** `scalar_len % new_dimension != 0`, then shifts to `new_dimension`.
	///
	/// # Errors
	///
	/// Returns [`DimensionShiftableBufferError::DimensionUnknown`] if `new_dimension == 0`.
	pub fn shift_dimension_padding(&mut self, new_dimension: usize, padding_value: T) -> Result<(), DimensionShiftableBufferError>
	where
		T: Clone,
	{
		if new_dimension == 0 {
			return Err(DimensionShiftableBufferError::DimensionUnknown);
		}
		let rem = self.entity.len() % new_dimension;
		if rem != 0 {
			self.entity.resize(self.entity.len() + (new_dimension - rem), padding_value);
		}
		self.dimension = new_dimension;
		Ok(())
	}

	/// Applies `f` to every scalar element in-place.
	pub fn for_each<F: FnMut(&mut T)>(&mut self, f: F) -> &mut Self {
		self.entity.iter_mut().for_each(f);
		self
	}

	/// Consumes `self` and returns the underlying flat `Vec<T>`.
	#[inline]
	#[must_use]
	pub fn into_vec(self) -> Vec<T> {
		self.entity
	}

	/// Legacy `v1.0` alias for [`Self::into_vec`]: consumes `self` and returns the underlying flat `Vec<T>`.
	#[inline]
	#[must_use]
	pub fn move_entity(self) -> Vec<T> {
		self.entity
	}

	/// Returns the underlying contiguous scalar slice `&[T]`.
	#[inline]
	#[must_use]
	pub fn as_slice(&self) -> &[T] {
		&self.entity
	}

	/// Returns the underlying contiguous mutable scalar slice `&mut [T]`.
	#[inline]
	#[must_use]
	pub fn as_mut_slice(&mut self) -> &mut [T] {
		&mut self.entity
	}

	/// Views the buffer as a zero-copy `&[[T; N]]` slice when `self.dimension == N` (`N > 0`).
	///
	/// # Errors
	///
	/// Returns [`DimensionShiftableBufferError::DimensionUnknown`] if `self.dimension == 0` or `N == 0`, or
	/// [`DimensionShiftableBufferError::DimensionRequirementMismatch`] if `self.dimension != N`.
	pub fn as_arrays<const N: usize>(&self) -> Result<&[[T; N]], DimensionShiftableBufferError> {
		if self.dimension == 0 || N == 0 {
			return Err(DimensionShiftableBufferError::DimensionUnknown);
		}
		if self.dimension != N {
			return Err(DimensionShiftableBufferError::DimensionRequirementMismatch {
				current: self.dimension,
				desired: N,
			});
		}
		Ok(self.entity.as_chunks::<N>().0)
	}

	/// Views the buffer as a zero-copy `&mut [[T; N]]` slice when `self.dimension == N` (`N > 0`).
	///
	/// # Errors
	///
	/// Returns [`DimensionShiftableBufferError::DimensionUnknown`] if `self.dimension == 0` or `N == 0`, or
	/// [`DimensionShiftableBufferError::DimensionRequirementMismatch`] if `self.dimension != N`.
	pub fn as_arrays_mut<const N: usize>(&mut self) -> Result<&mut [[T; N]], DimensionShiftableBufferError> {
		if self.dimension == 0 || N == 0 {
			return Err(DimensionShiftableBufferError::DimensionUnknown);
		}
		if self.dimension != N {
			return Err(DimensionShiftableBufferError::DimensionRequirementMismatch {
				current: self.dimension,
				desired: N,
			});
		}
		Ok(self.entity.as_chunks_mut::<N>().0)
	}

	/// Converts `self` into `Vec<[T; N]>` when `self.dimension == N` (`N > 0`). Works for non-`Clone` `T`.
	///
	/// # Errors
	///
	/// Returns [`DimensionShiftableBufferError::DimensionUnknown`] if `self.dimension == 0` or `N == 0`, or
	/// [`DimensionShiftableBufferError::DimensionRequirementMismatch`] if `self.dimension != N`.
	#[allow(clippy::missing_panics_doc)]
	pub fn into_arrays<const N: usize>(self) -> Result<Vec<[T; N]>, DimensionShiftableBufferError> {
		if self.dimension == 0 || N == 0 {
			return Err(DimensionShiftableBufferError::DimensionUnknown);
		}
		if self.dimension != N {
			return Err(DimensionShiftableBufferError::DimensionRequirementMismatch {
				current: self.dimension,
				desired: N,
			});
		}
		let count = self.entity.len() / N;
		let mut iter = self.entity.into_iter();
		let mut out = Vec::with_capacity(count);
		for _ in 0..count {
			out.push(core::array::from_fn(|_| iter.next().expect("checked exact multiple")));
		}
		Ok(out)
	}

	/// Clears all elements and resets `dimension` to `0`.
	pub fn clear(&mut self) {
		self.entity.clear();
		self.dimension = 0;
	}

	/// Returns the number of `dimension`-sized records currently stored (`scalar_len / dimension`).
	///
	/// # Errors
	///
	/// Returns [`DimensionShiftableBufferError::DimensionUnknown`] if `self.dimension == 0`.
	#[allow(clippy::len_without_is_empty)]
	pub fn len(&self) -> Result<usize, DimensionShiftableBufferError> {
		self.entity
			.len()
			.checked_div(self.dimension)
			.ok_or(DimensionShiftableBufferError::DimensionUnknown)
	}

	/// Returns an iterator over all `dimension`-sized record slices (`&[T]`).
	///
	/// # Errors
	///
	/// Returns [`DimensionShiftableBufferError::DimensionUnknown`] if `self.dimension == 0`.
	pub fn chunks(&self) -> Result<ChunksExact<'_, T>, DimensionShiftableBufferError> {
		if self.dimension == 0 {
			Err(DimensionShiftableBufferError::DimensionUnknown)
		} else {
			Ok(self.entity.chunks_exact(self.dimension))
		}
	}

	/// Returns a mutable iterator over all `dimension`-sized record slices (`&mut [T]`).
	///
	/// # Errors
	///
	/// Returns [`DimensionShiftableBufferError::DimensionUnknown`] if `self.dimension == 0`.
	pub fn chunks_mut(&mut self) -> Result<ChunksExactMut<'_, T>, DimensionShiftableBufferError> {
		if self.dimension == 0 {
			Err(DimensionShiftableBufferError::DimensionUnknown)
		} else {
			Ok(self.entity.chunks_exact_mut(self.dimension))
		}
	}

	/// Returns the `index`-th `dimension`-sized record as `&[T]`.
	///
	/// # Errors
	///
	/// Returns [`DimensionShiftableBufferError::DimensionUnknown`] if `self.dimension == 0`, or
	/// [`DimensionShiftableBufferError::OutOfRange`] if `index >= self.len()`.
	pub fn get(&self, index: usize) -> Result<&[T], DimensionShiftableBufferError> {
		if self.dimension == 0 {
			return Err(DimensionShiftableBufferError::DimensionUnknown);
		}
		let record_count = self.entity.len() / self.dimension;
		if index >= record_count {
			return Err(DimensionShiftableBufferError::OutOfRange {
				limit: record_count,
				requested: index,
			});
		}
		let begin = index * self.dimension;
		Ok(&self.entity[begin..begin + self.dimension])
	}

	/// Returns the `index`-th `dimension`-sized record as `&mut [T]`.
	///
	/// # Errors
	///
	/// Returns [`DimensionShiftableBufferError::DimensionUnknown`] if `self.dimension == 0`, or
	/// [`DimensionShiftableBufferError::OutOfRange`] if `index >= self.len()`.
	pub fn get_mut(&mut self, index: usize) -> Result<&mut [T], DimensionShiftableBufferError> {
		if self.dimension == 0 {
			return Err(DimensionShiftableBufferError::DimensionUnknown);
		}
		let record_count = self.entity.len() / self.dimension;
		if index >= record_count {
			return Err(DimensionShiftableBufferError::OutOfRange {
				limit: record_count,
				requested: index,
			});
		}
		let begin = index * self.dimension;
		Ok(&mut self.entity[begin..begin + self.dimension])
	}

	/// Removes and returns the `index`-th `dimension`-sized record as `Vec<T>`.
	///
	/// # Errors
	///
	/// Returns [`DimensionShiftableBufferError::DimensionUnknown`] if `dimension == 0`,
	/// [`DimensionShiftableBufferError::Empty`] if the buffer has 0 records, or
	/// [`DimensionShiftableBufferError::OutOfRange`] if `index >= len`.
	pub fn remove(&mut self, index: usize) -> Result<Vec<T>, DimensionShiftableBufferError> {
		let len = self.len()?;
		if len == 0 {
			return Err(DimensionShiftableBufferError::Empty);
		}
		if index >= len {
			return Err(DimensionShiftableBufferError::OutOfRange {
				limit: len - 1,
				requested: index,
			});
		}
		let begin = index * self.dimension;
		Ok(self.entity.drain(begin..begin + self.dimension).collect())
	}

	/// Pops and returns the last `dimension`-sized record as `Vec<T>`.
	///
	/// # Errors
	///
	/// Returns [`DimensionShiftableBufferError::DimensionUnknown`] if `dimension == 0`, or
	/// [`DimensionShiftableBufferError::Empty`] if the buffer is empty.
	pub fn pop(&mut self) -> Result<Vec<T>, DimensionShiftableBufferError> {
		if self.dimension == 0 {
			return Err(DimensionShiftableBufferError::DimensionUnknown);
		}
		if self.entity.len() < self.dimension {
			return Err(DimensionShiftableBufferError::Empty);
		}
		let split_at = self.entity.len() - self.dimension;
		Ok(self.entity.split_off(split_at))
	}

	/// Appends a single owned `[T; N]` record without requiring `T: Clone`.
	///
	/// If `self.dimension == 0` (empty uninitialized buffer) and `N > 0`, adopts `dimension = N`.
	///
	/// # Errors
	///
	/// Returns [`DimensionShiftableBufferError::DimensionUnknown`] if `N == 0`, or
	/// [`DimensionShiftableBufferError::DimensionRequirementMismatch`] if `self.dimension != N`.
	pub fn push_array<const N: usize>(&mut self, item: [T; N]) -> Result<(), DimensionShiftableBufferError> {
		if N == 0 {
			return Err(DimensionShiftableBufferError::DimensionUnknown);
		}
		if self.dimension == 0 {
			self.dimension = N;
		} else if self.dimension != N {
			return Err(DimensionShiftableBufferError::DimensionRequirementMismatch {
				current: self.dimension,
				desired: N,
			});
		}
		self.entity.extend(item);
		Ok(())
	}

	/// Clones and appends a single `dimension`-sized slice `v`.
	///
	/// If `self.dimension == 0` and `!v.is_empty()`, adopts `dimension = v.len()`.
	///
	/// # Errors
	///
	/// Returns [`DimensionShiftableBufferError::DimensionUnknown`] if `self.dimension == 0 && v.is_empty()`, or
	/// [`DimensionShiftableBufferError::DimensionRequirementMismatch`] if `v.len() != self.dimension`.
	pub fn push(&mut self, v: &[T]) -> Result<(), DimensionShiftableBufferError>
	where
		T: Clone,
	{
		if self.dimension == 0 {
			if v.is_empty() {
				return Err(DimensionShiftableBufferError::DimensionUnknown);
			}
			self.dimension = v.len();
			self.entity.extend_from_slice(v);
			return Ok(());
		}
		if v.len() != self.dimension {
			return Err(DimensionShiftableBufferError::DimensionRequirementMismatch {
				current: self.dimension,
				desired: v.len(),
			});
		}
		self.entity.extend_from_slice(v);
		Ok(())
	}

	/// Clones and appends a multi-record slice `vs` whose length is a multiple of `self.dimension`.
	///
	/// # Errors
	///
	/// Returns [`DimensionShiftableBufferError::DimensionUnknown`] if `self.dimension == 0`, or
	/// [`DimensionShiftableBufferError::DimensionRequirementMismatchWithMultipleDatum`] if `!vs.len().is_multiple_of(self.dimension)`.
	pub fn append(&mut self, vs: &[T]) -> Result<(), DimensionShiftableBufferError>
	where
		T: Clone,
	{
		if self.dimension == 0 {
			return Err(DimensionShiftableBufferError::DimensionUnknown);
		}
		if !vs.len().is_multiple_of(self.dimension) {
			return Err(DimensionShiftableBufferError::DimensionRequirementMismatchWithMultipleDatum {
				expected: self.dimension,
				number_of_source_datum: vs.len(),
			});
		}
		self.entity.extend_from_slice(vs);
		Ok(())
	}
}

impl<T> Index<usize> for DimensionShiftableBuffer<T> {
	type Output = [T];

	fn index(&self, index: usize) -> &Self::Output {
		self.get(index)
			.expect("DimensionShiftableBuffer index out of bounds or dimension unknown")
	}
}

impl<T> IndexMut<usize> for DimensionShiftableBuffer<T> {
	fn index_mut(&mut self, index: usize) -> &mut Self::Output {
		self.get_mut(index)
			.expect("DimensionShiftableBuffer index out of bounds or dimension unknown")
	}
}
