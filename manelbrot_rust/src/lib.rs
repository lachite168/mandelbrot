use pyo3::prelude::*;
use numpy::{PyArray1, PyArray2, PyArrayMethods};
use rayon::prelude::*;
use num_bigfloat::BigFloat;

#[pyfunction]
fn calculate_mandelbrot(
    py: Python,
    x_min_str: String,
    x_max_str: String,
    y_min_str: String,
    y_max_str: String,
    width: usize,
    height: usize,
    max_iter: usize,
) -> PyResult<Py<PyArray2<u32>>> {

    let x_min = BigFloat::parse(&x_min_str).unwrap();
    let x_max = BigFloat::parse(&x_max_str).unwrap();
    let y_min = BigFloat::parse(&y_min_str).unwrap();
    let y_max = BigFloat::parse(&y_max_str).unwrap();

    let width_bf = BigFloat::from(width as u64);
    let height_bf = BigFloat::from(height as u64);
    
    // 所有権ルール: (値 - &参照) / &参照
    let step_x = (x_max - &x_min) / &width_bf;
    let step_y = (y_max - &y_min) / &height_bf;

    let four = BigFloat::from(4.0);
    let two = BigFloat::from(2.0);

    let mut pixels = vec![0u32; width * height];

    pixels.par_iter_mut().enumerate().for_each(|(i, pixel)| {
        let x_idx = i % width;
        let y_idx = i / width;

        // 【修正箇所】 左辺をすべて .clone() して「値」にし、右辺を & で「参照」にします
        // cx = x_min + (step_x * x_idx)
        let cx = x_min.clone() + &(step_x.clone() * &BigFloat::from(x_idx as u64));
        let cy = y_min.clone() + &(step_y.clone() * &BigFloat::from(y_idx as u64));

        let mut zx = BigFloat::from(0.0);
        let mut zy = BigFloat::from(0.0);
        let mut iter = 0;

        // ループ内の演算も (値 * &参照) の形を徹底
        while (zx.clone() * &zx + zy.clone() * &zy) <= four && iter < max_iter {
            let zx_sq = zx.clone() * &zx;
            let zy_sq = zy.clone() * &zy;
            
            // next_zx = (zx_sq - &zy_sq) + &cx
            let next_zx = (zx_sq - &zy_sq) + &cx;
            
            // zy = (two * &zx) * &zy + &cy
            zy = (two.clone() * &zx) * &zy + &cy;
            zx = next_zx;
            
            iter += 1;
        }

        *pixel = iter as u32;
    });

    let array1 = PyArray1::from_vec(py, pixels);
    let array2 = array1.reshape((height, width))?;

    Ok(array2.unbind())
}

#[pymodule]
fn mandelbrot_rust(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(calculate_mandelbrot, m)?)?;
    Ok(())
}
