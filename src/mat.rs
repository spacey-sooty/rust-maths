use std::ops::Index;

#[derive(Debug, PartialEq, Copy, Clone)]
pub struct Matrix<const R: usize, const C: usize> {
    rows: [[f64; C]; R],
}

impl<const R: usize, const C: usize> Index<usize> for Matrix<R, C> {
    type Output = [f64; C];

    fn index(&self, index: usize) -> &Self::Output {
        return &self.rows[index];
    }
}

impl<const R: usize, const C: usize> Matrix<R, C> {
    pub fn from_rows(rows: [[f64; C]; R]) -> Self {
        Self { rows }
    }

    pub fn from_cols(cols: [[f64; R]; C]) -> Self {
        let mut rows: [[f64; C]; R] = [[0.0; C]; R];

        let mut row_i = 0;
        for col in cols {
            let mut col_i = 0;
            for col_val in col {
                rows[col_i][row_i] = col_val;
                col_i += 1;
            }
            row_i += 1;
        }

        Self { rows }
    }

    pub fn zeroed() -> Matrix<R, C> {
        Matrix::from_rows([[0.0; C]; R])
    }

    pub fn transpose(&self) -> Matrix<C, R> {
        let mut rows: [[f64; R]; C] = [[0.0; R]; C];

        let mut row_i = 0;
        for col in self.rows {
            let mut col_i = 0;
            for col_val in col {
                rows[col_i][row_i] = col_val;
                col_i += 1;
            }
            row_i += 1;
        }

        Matrix::<C, R> { rows }
    }
}

impl<const R: usize> Matrix<R, R> {
    pub fn inverse(&self) -> Option<Matrix<R, R>> {
        // 2x2 specialisation
        if R == 2 {
            let determinant = self.rows[0][0] * self.rows[1][1] - self.rows[0][1] * self.rows[1][0];
            if determinant == 0.0 {
                return None;
            }

            let mut input_clone = self.clone();
            input_clone.rows[0][0] = self.rows[1][1];
            input_clone.rows[0][1] = -self.rows[0][1];
            input_clone.rows[1][0] = -self.rows[1][0];
            input_clone.rows[1][1] = self.rows[0][0];

            return Some(1.0 / determinant * input_clone);
        }

        // invert the matrix using the gauss jordan method
        None
    }

    pub fn identity() -> Self {
        let mut rows: [[f64; R]; R] = [[0.0; R]; R];
        let mut row_count = 0;
        for row in &mut rows {
            row[row_count] = 1.0;
            row_count += 1;
        }

        Self { rows }
    }
}

impl<const R: usize, const C: usize> std::ops::Add<Matrix<R, C>>
    for Matrix<R, C>
{
    type Output = Matrix<R, C>;

    fn add(self, _rhs: Self::Output) -> Self::Output {
        let mut out: [[f64; R]; C] = [[0.0; R]; C];

        let mut row_i = 0;
        for (row_l, row_r) in self.rows.iter().zip(_rhs.rows.iter()) {
            let mut col_i = 0;
            for (val_l, val_r) in row_l.iter().zip(row_r.iter()) {
                out[col_i][row_i] = val_l + val_r;
                col_i += 1;
            }
            row_i += 1;
        }

        return Matrix::from_cols(out);
    }
}

impl<const R_FIRST: usize, const C_FIRST: usize, const C_SECOND: usize>
    std::ops::Mul<Matrix<R_FIRST, C_SECOND>> for Matrix<R_FIRST, C_FIRST>
{
    type Output = Matrix<R_FIRST, C_SECOND>;

    fn mul(self, _rhs: Matrix<R_FIRST, C_SECOND>) -> Self::Output {
        // multiply each row by each column then sum the results
        let mut rows: [[f64; C_SECOND]; R_FIRST] = [[0.0; C_SECOND]; R_FIRST];
        let col_major_rhs = _rhs.transpose();
        let mut row_i = 0;
        for row in self.rows {
            let mut col_i = 0;
            for col in col_major_rhs.rows {
                let mut sum = 0.0;
                for (row_val, col_val) in row.iter().zip(col.iter()) {
                    sum += row_val * col_val;
                }
                rows[row_i][col_i] = sum;
                col_i += 1;
            }
            row_i += 1;
        }

        return Matrix::from_rows(rows);
    }
}

impl<const R: usize, const C: usize> std::ops::Mul<Matrix<R, C>> for f64 {
    type Output = Matrix<R, C>;

    fn mul(self, _rhs: Matrix<R, C>) -> Self::Output {
        // multiply each row by each column then sum the results
        let mut rows: [[f64; C]; R] = [[0.0; C]; R];
        let mut row_i = 0;
        for row in _rhs.rows {
            let mut col_i = 0;
            for val in row {
                rows[row_i][col_i] = val * self;
                col_i += 1;
            }
            row_i += 1;
        }

        Self::Output { rows }
    }
}

impl<const R: usize, const C: usize> std::ops::Mul<f64> for Matrix<R, C> {
    type Output = Matrix<R, C>;

    fn mul(self, _rhs: f64) -> Self::Output {
        _rhs * self
    }
}

#[cfg(test)]
mod tests {
    use crate::mat::Matrix;

    #[test]
    fn test_from() {
        let row_major = [[0.0, 1.0], [0.0, 2.0]];
        let col_major = [[0.0, 0.0], [1.0, 2.0]];
        assert_eq!(Matrix::from_rows(row_major), Matrix::from_cols(col_major));
    }

    #[test]
    fn test_transpose() {
        let matrix = Matrix::from_rows([[0.0, 1.0], [0.0, 2.0]]);
        let transposed = Matrix::from_rows([[0.0, 0.0], [1.0, 2.0]]);
        assert_eq!(transposed, matrix.transpose());

        let matrix = Matrix::from_rows([[0.0, 1.0, 3.0], [0.0, 2.0, 4.0]]);
        let transposed = Matrix::from_rows([[0.0, 0.0], [1.0, 2.0], [3.0, 4.0]]);
        assert_eq!(transposed, matrix.transpose());
    }

    #[test]
    fn test_col_and_row() {
        let matrix = Matrix::from_rows([[0.0, 1.0], [0.0, 2.0]]);
        assert_eq!(matrix[0], [0.0, 1.0]);
        assert_eq!(matrix[1], [0.0, 2.0]);
    }

    #[test]
    fn test_matrix_mul() {
        let matrix_1 = Matrix::from_rows([[1.0, 2.0], [3.0, 4.0]]);
        let matrix_2 = Matrix::from_rows([[1.0, 2.0], [3.0, 4.0]]);
        let mul = Matrix::from_rows([[7.0, 10.0], [15.0, 22.0]]);
        assert_eq!(mul, matrix_1 * matrix_2);
    }

    #[test]
    fn test_matrix_add() {
        let matrix_1 = Matrix::from_rows([[1.0, 2.0], [3.0, 4.0]]);
        let matrix_2 = Matrix::from_rows([[1.0, 2.0], [3.0, 4.0]]);
        let added = Matrix::from_rows([[2.0, 4.0], [6.0, 8.0]]);
        assert_eq!(added, matrix_1 + matrix_2);
    }

    #[test]
    fn test_scalar_mul() {
        let matrix_1 = Matrix::from_rows([[1.0, 2.0], [3.0, 4.0]]);
        let mul = Matrix::from_rows([[2.0, 4.0], [6.0, 8.0]]);
        assert_eq!(mul, matrix_1 * 2.0);
    }

    #[test]
    fn test_identity() {
        let identity_1 = Matrix::from_rows([[1.0, 0.0], [0.0, 1.0]]);
        let identity_2 = Matrix::<2, 2>::identity();
        assert_eq!(identity_1, identity_2);
    }

    #[test]
    fn test_inverse() {
        let matrix_1 = Matrix::from_rows([[1.0, 2.0], [3.0, 4.0]]).inverse().unwrap();
        let inverse = Matrix::from_rows([[-2.0, 1.0], [1.5, -0.5]]);
        assert_eq!(matrix_1, inverse);
    }
}
