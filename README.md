[![github]](https://github.com/usagi/dimension_shiftable_buffer)&ensp;[![crates-io]](https://crates.io/crates/dimension_shiftable_buffer)&ensp;[![docs-rs]](https://docs.rs/dimension_shiftable_buffer)&ensp;[![ci]](https://github.com/usagi/dimension_shiftable_buffer/actions/workflows/ci.yml)

[github]: https://img.shields.io/badge/github-8da0cb?style=for-the-badge&labelColor=555555&logo=github
[crates-io]: https://img.shields.io/badge/crates.io-fc8d62?style=for-the-badge&labelColor=555555&logo=rust
[docs-rs]: https://img.shields.io/badge/docs.rs-66c2a5?style=for-the-badge&labelColor=555555&logo=docs.rs
[ci]: https://img.shields.io/github/actions/workflow/status/usagi/dimension_shiftable_buffer/ci.yml?style=for-the-badge&labelColor=555555&logo=githubactions&label=CI

# `dimension_shiftable_buffer`

Safe (`#![forbid(unsafe_code)]`), zero-dependency, `#![no_std]` (`alloc`) contiguous buffer whose tuple dimension `N` can be inspected, indexed, iterated, and shifted dynamically at runtime — with zero-copy bridges to and from compile-time `[T; N]` slices and `Vec<[T; N]>`.

For compile-time `Vec<T> <-> Vec<[T; N]>` and `&[T] <-> &[[T; N]]` trait extensions on standard types, see the companion crate [`vec-dimension-shift`](https://crates.io/crates/vec-dimension-shift).

## Highlights (`v2.0.0`)

- **Zero Dependencies & `#![no_std]` (`alloc`)**: Pure safe Rust (`#![forbid(unsafe_code)]`), works for **any `T`** (no `PartialOrd` or `Clone` constraint on `DimensionShiftableBuffer<T>`).
- **Runtime Dimension Shifting on a Single Allocation**: `shift_dimension`, `shift_dimension_truncate`, `shift_dimension_padding`, `set_dimension`, `chunks`, `chunks_mut`, and `dsb[i]` indexing.
- **Zero-Copy Const-Generic `[T; N]` Bridges**: `from_arrays::<N>(Vec<[T; N]>)`, `as_arrays::<N>() -> &[[T; N]]`, `as_arrays_mut::<N>()`, and `into_arrays::<N>()`.
- **CSV / TSV / DSV Support (`feature = "csv"`, default)**: `from_csv`, `from_csv_dimensional`, `to_csv`, and `to_csv_dimensional`.

## Usage

```toml
[dependencies]
dimension_shiftable_buffer = "2.0"
```

```rust
use dimension_shiftable_buffer::DimensionShiftableBuffer;

fn main() {
	let mut dsb = DimensionShiftableBuffer::new(vec![0_u8, 1, 2, 3, 4, 5], 2).unwrap();
	dsb.push_array([6, 7]).unwrap();
	dsb.push(&[8, 9, 10, 11][..2]).unwrap();
	dsb.append(&[10, 11]).unwrap();

	assert_eq!(&dsb[0], &[0, 1]);
	assert_eq!(dsb.len().unwrap(), 6);

	// Re-view the exact same contiguous allocation as 3D triples:
	dsb.shift_dimension(3).unwrap();
	assert_eq!(dsb.len().unwrap(), 4);
	assert_eq!(
		dsb.as_arrays::<3>().unwrap(),
		&[[0, 1, 2], [3, 4, 5], [6, 7, 8], [9, 10, 11]]
	);
}
```

## Examples

- [`examples/example1.rs`](examples/example1.rs) — Basic `push`, `append`, `shift_dimension`, and `as_slice`
- [`examples/example2.rs`](examples/example2.rs) — `shift_dimension_truncate` and `shift_dimension_padding`
- [`examples/example3.rs`](examples/example3.rs) — `Csv` (`from_csv`, `to_csv`, `to_csv_dimensional`)

## License

- [MIT](LICENSE.md)

## Author

- USAGI.NETWORK / Usagi Ito <https://usagi.network/>
