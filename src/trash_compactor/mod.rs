use crate::common::calculate_columns;
use crate::common::calculate_height;
use crate::common::digits;
use crate::common::pow;

const RAW: &str = include_str!("input.txt");
const HEIGHT: usize = calculate_height(RAW);
const COLUMNS: usize = calculate_columns(RAW);
const TERM_COUNT: usize = HEIGHT - 1;
const GRID: EquationGrid<COLUMNS, TERM_COUNT> = EquationGrid::parse(RAW);
const RESULT: EvaluationResult = GRID.evaluate();

#[inline]
pub const fn solve() -> EvaluationResult {
    RESULT
}

#[derive(Debug, Clone, Copy)]
#[repr(u8)]
enum Operator {
    Add,
    Multiply,
}

#[derive(Debug, Clone, Copy)]
struct ColumnarOperation<const TERMS: usize> {
    terms: [usize; TERMS],
    indentations: [usize; TERMS],
    operator: Operator,
}

#[derive(Debug, Clone, Copy)]
pub struct ColumnResult {
    pub nominal: usize,
    pub spatial: usize,
}

#[derive(Debug, Clone, Copy)]
#[repr(transparent)]
struct EquationGrid<const COLS: usize, const ROWS: usize> {
    columns: [ColumnarOperation<ROWS>; COLS],
}

#[derive(Debug, Clone, Copy)]
pub struct EvaluationResult {
    pub total_nominal: usize,
    pub total_spatial: usize,
}

impl<const TERMS: usize> ColumnarOperation<TERMS> {
    pub const fn evaluate(&self) -> ColumnResult {
        ColumnResult {
            nominal: self.evaluate_nominal(),
            spatial: self.evaluate_spatial(),
        }
    }

    const fn evaluate_nominal(&self) -> usize {
        match self.operator {
            Operator::Add => {
                let mut sum = 0;
                let mut i = 0;
                while i < TERMS {
                    sum += self.terms[i];
                    i += 1;
                }
                sum
            }
            Operator::Multiply => {
                let mut product = 1;
                let mut i = 0;
                while i < TERMS {
                    product *= self.terms[i];
                    i += 1;
                }
                product
            }
        }
    }

    const fn evaluate_spatial(&self) -> usize {
        let mut min_indent = usize::MAX;
        let mut max_extent = 0;
        let mut i = 0;

        while i < TERMS {
            let indent = self.indentations[i];
            let width = digits(self.terms[i]) as usize;
            let extent = indent + width;

            if indent < min_indent {
                min_indent = indent;
            }

            if extent > max_extent {
                max_extent = extent;
            }

            i += 1;
        }

        let mut acc = match self.operator {
            Operator::Add => 0,
            Operator::Multiply => 1,
        };

        let mut k = max_extent;
        while k > min_indent {
            k -= 1;

            let mut composed_number = 0;
            let mut row = 0;

            while row < TERMS {
                let term = self.terms[row];
                let indent = self.indentations[row];
                let len = digits(term) as usize;

                if k >= indent && k < indent + len {
                    let digit_idx = k - indent;
                    let power = (len - 1 - digit_idx) as u32;
                    let digit = (term / pow(10, power)) % 10;

                    composed_number = (composed_number * 10) + digit;
                }

                row += 1;
            }

            match self.operator {
                Operator::Add => acc += composed_number,
                Operator::Multiply => acc *= composed_number,
            }
        }

        acc
    }
}

impl<const COLS: usize, const ROWS: usize> EquationGrid<COLS, ROWS> {
    pub const fn parse(input: &str) -> Self {
        let mut columns: [ColumnarOperation<ROWS>; COLS] = unsafe { core::mem::zeroed() };

        let bytes = input.as_bytes();
        let mut cursor = 0;
        let mut row_idx = 0;
        let mut col_idx = 0;
        let mut line_start_idx = 0;

        while cursor < bytes.len() {
            let b = bytes[cursor];

            if b == b'\n' {
                row_idx += 1;
                col_idx = 0;
                cursor += 1;
                line_start_idx = cursor;
                continue;
            }

            if b == b' ' {
                cursor += 1;
                continue;
            }

            if row_idx < ROWS {
                let mut num = 0;
                let indentation = cursor - line_start_idx;

                while cursor < bytes.len() {
                    let digit = bytes[cursor];
                    if digit >= b'0' && digit <= b'9' {
                        num = num * 10 + (digit - b'0') as usize;
                        cursor += 1;
                    } else {
                        break;
                    }
                }

                columns[col_idx].terms[row_idx] = num;
                columns[col_idx].indentations[row_idx] = indentation;
                col_idx += 1;
            } else {
                if b == b'+' {
                    columns[col_idx].operator = Operator::Add;
                } else if b == b'*' {
                    columns[col_idx].operator = Operator::Multiply;
                }

                cursor += 1;
                col_idx += 1;
            }
        }

        Self { columns }
    }

    pub const fn evaluate(&self) -> EvaluationResult {
        let mut total_nominal = 0;
        let mut total_spatial = 0;
        let mut i = 0;

        while i < COLS {
            let res = self.columns[i].evaluate();
            total_nominal += res.nominal;
            total_spatial += res.spatial;
            i += 1;
        }

        EvaluationResult {
            total_nominal,
            total_spatial,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE_RAW: &str = include_str!("input-example.txt");
    const EXAMPLE_HEIGHT: usize = calculate_height(EXAMPLE_RAW);
    const EXAMPLE_COLUMNS: usize = calculate_columns(EXAMPLE_RAW);
    const EXAMPLE_TERM_COUNT: usize = EXAMPLE_HEIGHT - 1;
    const EXAMPLE_GRID: EquationGrid<EXAMPLE_COLUMNS, EXAMPLE_TERM_COUNT> =
        EquationGrid::parse(EXAMPLE_RAW);
    const EXAMPLE_RESULT: EvaluationResult = EXAMPLE_GRID.evaluate();

    #[test]
    pub fn test_total_nominal_example() {
        assert_eq!(EXAMPLE_RESULT.total_nominal, 4277556);
    }

    #[test]
    pub fn test_total_nominal() {
        assert_eq!(RESULT.total_nominal, 5361735137219);
    }

    #[test]
    pub fn test_total_spatial_example() {
        assert_eq!(EXAMPLE_RESULT.total_spatial, 3263827);
    }

    #[test]
    pub fn test_total_spatial() {
        assert_eq!(RESULT.total_spatial, 11744693538946);
    }
}
