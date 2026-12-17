use dimension_shiftable_buffer::{Csv, DimensionShiftableBuffer, DimensionShiftableBufferError};

fn example_csv() {
	let delimiter = " ";
	let source = "0.0 1.0 2.0 3.0 4.0 5.0 6.0 7.0 8.0 9.0 10.0 11.0 12.0 13.0 14.0 15.0 16.0 17.0";
	let dimension = 3;
	let mut dsb = DimensionShiftableBuffer::<f32>::from_csv(source, dimension, delimiter).unwrap();
	dsb.for_each(|v| *v += 0.1);
	for n in 0..dsb.len().unwrap() {
		for v in dsb.get_mut(n).unwrap() {
			*v *= *v;
		}
	}
	for i in 0..18 {
		match dsb.get(i) {
			Ok(dimensional_elements) => {
				for (i_sub, actual) in dimensional_elements.iter().enumerate() {
					let i_flatten = u16::try_from(i * dimension + i_sub).unwrap();
					let base = f32::from(i_flatten) + 0.1;
					let expected = base * base;
					assert!((actual - expected).abs() < 1e-5);
				}
			}
			Err(DimensionShiftableBufferError::OutOfRange { .. }) => {}
			Err(e) => panic!("unexpected err: {e:?}"),
		}
	}
	println!("<<print CSV, as a sequential slice>>\n{}", dsb.to_csv(", "));
	println!(
		"<<print CSV, as a dimensional slices>>\n{}",
		dsb.to_csv_dimensional(", ", "\n").unwrap()
	);
}

fn main() {
	example_csv();
}
