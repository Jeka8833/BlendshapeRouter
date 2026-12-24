//! Shape matrices of the face and the tongue, made by `tools/convert_matrices.py`.
use crate::Parameter;
use std::sync::LazyLock;

const FORMAT: u32 = 1;

/// `K = R^T * R` for the shapes of one mesh, where `|R * x|` is the movement of all vertices.
#[derive(Debug)]
pub(crate) struct ShapeMatrix {
    /// Shapes in the order of rows and columns.
    pub(crate) shapes: Vec<Parameter>,
    /// The full symmetric matrix by columns.
    pub(crate) products: Vec<f64>,
}

pub(crate) static FACE: LazyLock<ShapeMatrix> = LazyLock::new(|| {
    ShapeMatrix::read(include_bytes!("../data/face_custom.bin")).expect("checked by a test")
});
pub(crate) static TONGUE: LazyLock<ShapeMatrix> = LazyLock::new(|| {
    ShapeMatrix::read(include_bytes!("../data/tongue_vrcft.bin")).expect("checked by a test")
});

/// How far the vertices of the face and the tongue are moved by weights of shapes: `|R * x|`. With the
/// difference of two poses it is the error that the solver makes small. For tests and measurements.
pub fn movement(shapes: &[(Parameter, f64)]) -> f64 {
    let square = |matrix: &ShapeMatrix| {
        let mut x = vec![0.0; matrix.shapes.len()];
        for (shape, weight) in shapes {
            matrix.row(*shape).into_iter().for_each(|row| x[row] = *weight);
        }
        matrix.square(&x)
    };
    (square(&FACE) + square(&TONGUE)).max(0.0).sqrt()
}

impl ShapeMatrix {
    /// Row and column of a shape.
    pub(crate) fn row(&self, shape: Parameter) -> Option<usize> {
        self.shapes.iter().position(|s| *s == shape)
    }

    /// `|R * x|^2`: how far the vertices are moved by the weights of all shapes.
    pub(crate) fn square(&self, x: &[f64]) -> f64 {
        let columns = self.products.chunks_exact(x.len()).zip(x);
        columns.map(|(k, a)| a * k.iter().zip(x).map(|(k, b)| k * b).sum::<f64>()).sum()
    }

    /// `None` if the file is damaged or has another format.
    fn read(data: &[u8]) -> Option<Self> {
        let (header, data) = data.split_first_chunk::<12>()?;
        let word = |at: usize| Some(u32::from_le_bytes(header.get(at..at + 4)?.try_into().ok()?));
        let count = word(8)? as usize;
        if &header[..4] != b"BRMX" || word(4)? != FORMAT || count > Parameter::ALL.len() {
            return None;
        }
        let (shapes, elements) = data.split_at_checked(2 * count)?;
        let shape = |b: &[u8; 2]| Parameter::from_number(u16::from_le_bytes(*b).into());
        let shapes = shapes.as_chunks().0.iter().map(shape).collect::<Option<Vec<_>>>()?;
        let (elements, []) = elements.as_chunks::<8>() else { return None };
        if elements.len() != count * (count + 1) / 2 {
            return None;
        }
        let mut elements = elements.iter().map(|b| f64::from_le_bytes(*b));
        let mut products = vec![0.0; count * count];
        for i in 0..count {
            for j in i..count {
                let value = elements.next()?;
                products[i * count + j] = value;
                products[j * count + i] = value;
            }
        }
        Some(Self { shapes, products })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn files_are_complete() {
        let (face, tongue) = (&*FACE, &*TONGUE);
        assert_eq!((face.shapes.len(), tongue.shapes.len()), (85, 12));
        // Every shape of Unified Expressions except one, and the eyes.
        let mut shapes = [face.shapes.clone(), tongue.shapes.clone()].concat();
        shapes.sort_unstable();
        let expected = Parameter::ALL[..98].iter().filter(|p| **p != Parameter::SoftPalateClose);
        assert!(shapes.iter().eq(expected));
    }

    #[test]
    fn products_match_the_source() {
        // Lengths of the columns of SVt in the .npz files.
        use Parameter::*;
        let near = |a: f64, b: f64| assert!((a - b).abs() < 1e-10 * b, "{a} {b}");
        near(movement(&[(JawOpen, 1.0)]), JAW_OPEN);
        near(movement(&[(CheekSuckRight, 1.0)]), CHEEK_SUCK_RIGHT);
        near(movement(&[(JawOpen, 1.0), (MouthClosed, -0.5)]), JAW_OPEN_HALF_CLOSED);
        near(movement(&[(TongueOut, 1.0), (TongueUp, 0.25)]), TONGUE_OUT_UP);
    }
    const JAW_OPEN: f64 = 107.09572540880686;
    const CHEEK_SUCK_RIGHT: f64 = 4.8639844312367115;
    const JAW_OPEN_HALF_CLOSED: f64 = 141.76280750004548;
    const TONGUE_OUT_UP: f64 = 118.9691354059699;

    #[test]
    fn damaged_file_is_rejected() {
        let good = include_bytes!("../data/tongue_vrcft.bin");
        assert!(ShapeMatrix::read(good).is_some());
        assert!(ShapeMatrix::read(&good[..good.len() - 8]).is_none());
        assert!(ShapeMatrix::read(&good[..10]).is_none());
        let mut other_format = good.to_vec();
        other_format[4] = 2;
        assert!(ShapeMatrix::read(&other_format).is_none());
    }
}
