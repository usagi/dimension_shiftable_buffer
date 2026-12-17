use dimension_shiftable_buffer::DimensionShiftableBuffer;

fn example_u8() {
	let mut dsb = DimensionShiftableBuffer::<u8>::new(vec![], 2).unwrap();
	dsb.push(&[0_u8, 1]).unwrap();
	dsb.push(&[2_u8, 3]).unwrap();
	dsb.append(&[4_u8, 5, 6, 7, 8, 9, 10, 11]).unwrap();
	for index in 0..dsb.len().unwrap() {
		let idx_u8 = u8::try_from(index).unwrap();
		assert_eq!(dsb.get(index).unwrap(), &[idx_u8 * 2, idx_u8 * 2 + 1]);
	}
	dsb.shift_dimension(3).unwrap();
	dsb.push(&[12_u8, 13, 14]).unwrap();
	assert_eq!(dsb.get(0).unwrap(), &[0_u8, 1, 2]);
	assert_eq!(dsb.get(1).unwrap(), &[3_u8, 4, 5]);
	assert_eq!(dsb.get(2).unwrap(), &[6_u8, 7, 8]);
	assert_eq!(dsb.get(3).unwrap(), &[9_u8, 10, 11]);
	assert_eq!(dsb.get(4).unwrap(), &[12_u8, 13, 14]);
	let linear_slice = dsb.as_slice();
	assert_eq!(linear_slice, &[0_u8, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14]);
}

fn main() {
	example_u8();
}
