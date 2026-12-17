use dimension_shiftable_buffer::{DimensionShiftableBuffer, DimensionShiftableBufferError};

#[derive(Debug, PartialEq, Eq)]
struct NonClonePoint(i32);

#[test]
fn non_clone_non_partial_ord_const_generic_bridges_and_indexing() {
	let mut buf =
		DimensionShiftableBuffer::from_arrays(vec![[NonClonePoint(1), NonClonePoint(2)], [NonClonePoint(3), NonClonePoint(4)]]).unwrap();
	assert_eq!(buf.dimension(), 2);
	assert_eq!(buf.scalar_len(), 4);
	assert!(!buf.is_empty());

	buf.push_array([NonClonePoint(5), NonClonePoint(6)]).unwrap();
	buf[1][0] = NonClonePoint(30);
	assert_eq!(&buf[1], &[NonClonePoint(30), NonClonePoint(4)]);

	// Shift 6 elements from 2D -> 3D without cloning!
	buf.set_dimension(3).unwrap();
	assert_eq!(buf.chunks().unwrap().count(), 2);
	for chunk in buf.chunks_mut().unwrap() {
		chunk[0].0 += 100;
	}
	assert_eq!(
		buf.as_arrays::<3>().unwrap(),
		&[
			[NonClonePoint(101), NonClonePoint(2), NonClonePoint(30)],
			[NonClonePoint(104), NonClonePoint(5), NonClonePoint(6)]
		]
	);
	let arrays = buf.into_arrays::<3>().unwrap();
	assert_eq!(arrays.len(), 2);
}

#[test]
fn zero_dimension_and_exact_padding_regression_guards() {
	// `dimension == 0` must never divide by zero!
	assert_eq!(
		DimensionShiftableBuffer::<u8>::new(vec![], 0),
		Err(DimensionShiftableBufferError::DimensionUnknown)
	);
	let mut cleared = DimensionShiftableBuffer::with_capacity(2, 4).unwrap();
	cleared.clear();
	assert_eq!(cleared.dimension(), 0);
	assert_eq!(cleared.get(0), Err(DimensionShiftableBufferError::DimensionUnknown));
	assert_eq!(cleared.get_mut(1), Err(DimensionShiftableBufferError::DimensionUnknown));
	assert_eq!(cleared.shift_dimension(0), Err(DimensionShiftableBufferError::DimensionUnknown));
	assert_eq!(
		cleared.shift_dimension_truncate(0),
		Err(DimensionShiftableBufferError::DimensionUnknown)
	);
	assert_eq!(
		cleared.shift_dimension_padding(0, 0),
		Err(DimensionShiftableBufferError::DimensionUnknown)
	);

	// Exact-multiple padding must NOT append a spurious extra chunk:
	let mut exact = DimensionShiftableBuffer::new(vec![1, 2, 3, 4], 2).unwrap();
	exact.shift_dimension_padding(2, 99).unwrap();
	assert_eq!(exact.into_vec(), vec![1, 2, 3, 4]);
}

#[cfg(feature = "csv")]
#[test]
fn csv_dimensional_roundtrip_and_empty_input() {
	use dimension_shiftable_buffer::Csv;

	let empty = DimensionShiftableBuffer::<i32>::from_csv("", 3, ",").unwrap();
	assert!(empty.is_empty());

	let dsb = DimensionShiftableBuffer::new(vec![10, 20, 30, 40, 50, 60], 3).unwrap();
	let dim_text = dsb.to_csv_dimensional(", ", "\n").unwrap();
	let parsed = DimensionShiftableBuffer::<i32>::from_csv_dimensional(&dim_text, ", ", "\n").unwrap();
	assert_eq!(parsed, dsb);
}
