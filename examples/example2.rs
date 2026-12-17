use dimension_shiftable_buffer::DimensionShiftableBuffer;

fn example_f32() {
	let entity = vec![1.1_f32, 1.2, 1.3, 2.1, 2.2, 2.3, 3.1, 3.2, 3.3];
	let dimension = 1;

	let mut dsb = DimensionShiftableBuffer::<f32>::new(entity, dimension).unwrap();

	let d1_i3 = dsb.get(3).unwrap();
	assert!((d1_i3[0] - 2.1_f32).abs() < f32::EPSILON);

	dsb.shift_dimension(3).unwrap();

	let d3_i2 = dsb.get(2).unwrap();
	assert_eq!(d3_i2.len(), 3);
	assert!((d3_i2[0] - 3.1_f32).abs() < f32::EPSILON);
	assert!((d3_i2[1] - 3.2_f32).abs() < f32::EPSILON);
	assert!((d3_i2[2] - 3.3_f32).abs() < f32::EPSILON);

	assert!(dsb.shift_dimension(2).is_err(), "Detect an unexpected false-ok.");

	dsb.shift_dimension_truncate(2).unwrap();

	let d2_i1 = dsb.get(1).unwrap();
	assert!((d2_i1[0] - 1.3_f32).abs() < f32::EPSILON);
	assert!((d2_i1[1] - 2.1_f32).abs() < f32::EPSILON);

	dsb.shift_dimension_padding(7, f32::NAN).unwrap();
	let d7_i1 = dsb.get(1).unwrap();
	let expected = [3.2_f32, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN];
	assert_eq!(format!("{d7_i1:?}"), format!("{expected:?}"));
}

fn main() {
	example_f32();
}
