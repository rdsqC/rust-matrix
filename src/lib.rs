use num_traits::Zero;

pub fn add(left: u64, right: u64) -> u64 {
    left + right
}

#[derive(PartialEq, Clone)]
pub struct Matrix<T, const ROWS: usize, const COLS: usize> {
    data: [[T; COLS]; ROWS],
}

impl<T, const R: usize, const C: usize> Matrix<T, R, C> {
    fn new(data: [[T; C]; R]) -> Self {
        Self { data }
    }
}

use std::ops;

impl<'a, 'b, T, const R: usize, const C: usize> ops::Add<&'b Matrix<T, R, C>>
    for &'a Matrix<T, R, C>
where
    &'a T: ops::Add<&'b T, Output = T>,
    T: Zero + Copy,
{
    type Output = Matrix<T, R, C>;
    fn add(self, rhs: &'b Matrix<T, R, C>) -> Self::Output {
        let mut result_data = [[T::zero(); C]; R];
        self.data
            .iter()
            .zip(rhs.data.iter())
            .zip(result_data.iter_mut())
            .for_each(|((row_self, row_rhs), row_result)| {
                row_self
                    .iter()
                    .zip(row_rhs.iter())
                    .zip(row_result.iter_mut())
                    .for_each(|((item_self, item_rhs), item_result)| {
                        *item_result = item_self + item_rhs;
                    });
            });
        Matrix::new(result_data)
    }
}

impl<T, const R: usize, const C: usize> ops::Add<Matrix<T, R, C>> for Matrix<T, R, C>
where
    T: Zero + Copy,
    for<'a, 'b> &'a T: ops::Add<&'b T, Output = T>,
{
    type Output = Matrix<T, R, C>;
    fn add(self, rhs: Matrix<T, R, C>) -> Self::Output {
        &self + &rhs
    }
}
impl<'a, T, const R: usize, const C: usize> ops::Add<Matrix<T, R, C>> for &'a Matrix<T, R, C>
where
    T: Zero + Copy,
    for<'b> &'a T: ops::Add<&'b T, Output = T>,
{
    type Output = Matrix<T, R, C>;
    fn add(self, rhs: Matrix<T, R, C>) -> Self::Output {
        self + &rhs
    }
}
impl<'b, T, const R: usize, const C: usize> ops::Add<&'b Matrix<T, R, C>> for Matrix<T, R, C>
where
    T: Zero + Copy,
    for<'a> &'a T: ops::Add<&'b T, Output = T>,
{
    type Output = Matrix<T, R, C>;
    fn add(self, rhs: &'b Matrix<T, R, C>) -> Self::Output {
        &self + rhs
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_works() {
        let array1 = [
            [0., 1., 2.], //
            [3., 4., 5.], //
            [6., 7., 8.], //
        ];
        let array2 = [
            [2., 3., 4.], //
            [5., 6., 5.], //
            [4., 3., 2.], //
        ];
        let m1 = Matrix::new(array1);
        let m2 = Matrix::new(array2);

        let added_array = {
            let mut result = [[0f32; 3]; 3];
            array1
                .iter()
                .zip(array2.iter())
                .zip(result.iter_mut())
                .for_each(|((row1, row2), row_result)| {
                    row1.iter()
                        .zip(row2.iter())
                        .zip(row_result.iter_mut())
                        .for_each(|((item1, item2), item_result)| {
                            *item_result = item1 + item2;
                        });
                });
            result
        };

        println!("{:?}", added_array);

        assert_eq!((&m1 + &m2).data, added_array);
        assert_eq!((&m1 + m2.clone()).data, added_array);
        assert_eq!((m1.clone() + &m2).data, added_array);
        assert_eq!((m1.clone() + m2.clone()).data, added_array);
    }
}
