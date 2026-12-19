//! Householder QR factorization and least squares (B.5: never normal
//! equations).
//!
//! Reference: Golub & Van Loan, *Matrix Computations*, 4th ed., §5.2
//! (Householder reduction) and §5.3 (least squares via QR). The reflector for
//! column `k` is chosen with `alpha = -sign(x_0) * ||x||` so the leading entry
//! does not cancel (Golub & Van Loan, algorithm 5.1.1).

/// Errors from factorization or triangular solves.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum QrError {
    /// The coefficient matrix has no rows or no columns.
    Empty,
    /// Rows have differing lengths (caller bug; matrices are rectangular).
    Ragged,
    /// Fewer rows than columns: the least-squares problem is underdetermined.
    /// Callers map this to `E_NOT_ENOUGH_OBS`.
    Underdetermined { rows: usize, cols: usize },
    /// Numerical rank below the column count: `rank` leading R diagonals pass
    /// the tolerance. Callers map this to `E_SINGULAR_MATRIX`.
    RankDeficient { rank: usize, cols: usize },
}

impl std::fmt::Display for QrError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            QrError::Empty => write!(f, "matrix has zero rows or columns"),
            QrError::Ragged => write!(f, "matrix rows have differing lengths"),
            QrError::Underdetermined { rows, cols } => {
                write!(f, "underdetermined system: {rows} rows < {cols} columns")
            }
            QrError::RankDeficient { rank, cols } => {
                write!(f, "rank-deficient system: rank {rank} < {cols} columns")
            }
        }
    }
}

impl std::error::Error for QrError {}

/// Result of [`qr_decompose`]: packed Householder vectors and the diagonal of
/// `R`.
#[derive(Debug, Clone)]
pub struct QrFactor {
    rows: usize,
    cols: usize,
    /// Row-major `rows x cols` packed matrix: below the diagonal the Householder
    /// reflector vectors `v` (with implicit leading 1), on and above the
    /// diagonal the factor `R`.
    qr: Vec<f64>,
    /// Diagonal of `R`, length `min(rows, cols)`.
    r_diag: Vec<f64>,
    rank: usize,
}

impl QrFactor {
    /// Numerical rank (count of `|R_kk|` above the tolerance).
    pub fn rank(&self) -> usize {
        self.rank
    }

    /// Diagonal of the upper-triangular factor `R`.
    pub fn r_diag(&self) -> &[f64] {
        &self.r_diag
    }

    /// Dimensions of the decomposed matrix.
    pub fn dims(&self) -> (usize, usize) {
        (self.rows, self.cols)
    }

    /// Solve `min ||A x - b||_2` from this factorization (Golub & Van Loan
    /// §5.3): apply `Q^T`, then back-substitute through `R`.
    ///
    /// # Errors
    ///
    /// [`QrError::Underdetermined`] when `rows < cols`, [`QrError::Empty`]
    /// when `b` length differs from `rows`, [`QrError::RankDeficient`] when
    /// the numerical rank is below `cols`.
    pub fn solve(&self, b: &[f64]) -> Result<Vec<f64>, QrError> {
        let (rows, cols) = (self.rows, self.cols);
        if rows < cols {
            return Err(QrError::Underdetermined { rows, cols });
        }
        if b.len() != rows {
            return Err(QrError::Empty);
        }
        if self.rank < cols {
            return Err(QrError::RankDeficient {
                rank: self.rank,
                cols,
            });
        }
        let mut y = b.to_vec();
        apply_qt(self, &mut y);
        let mut x = vec![0.0f64; cols];
        for j in (0..cols).rev() {
            let mut sum = y[j];
            for k in (j + 1)..cols {
                sum -= self.qr[j * cols + k] * x[k];
            }
            let diag = self.r_diag[j];
            if diag == 0.0 {
                return Err(QrError::RankDeficient {
                    rank: self.rank,
                    cols,
                });
            }
            x[j] = sum / diag;
        }
        Ok(x)
    }

    /// Residual sum of squares `||A x - b||^2` for the least-squares solution
    /// `x = argmin`, computed from the orthogonal component of `Q^T b`
    /// (entries `cols..rows`). This is numerically far more accurate than
    /// `sum (b_i - a_i x)^2`, which cancels catastrophically when `|a_i x|`
    /// dwarfs the residual.
    ///
    /// # Errors
    ///
    /// [`QrError::Empty`] when `b` length differs from `rows`.
    pub fn residual_ss(&self, b: &[f64]) -> Result<f64, QrError> {
        if b.len() != self.rows {
            return Err(QrError::Empty);
        }
        let mut y = b.to_vec();
        apply_qt(self, &mut y);
        Ok((self.cols..self.rows).map(|i| y[i] * y[i]).sum())
    }

    /// The upper-triangular factor `R` as a `k x k` matrix (`k =
    /// min(rows, cols)`); entries below the diagonal are zero. The diagonal
    /// comes from [`Self::r_diag`] because packed storage keeps the reflector
    /// component at `(k, k)`.
    pub fn r_upper(&self) -> Vec<Vec<f64>> {
        let (rows, cols) = (self.rows, self.cols);
        let k = rows.min(cols);
        (0..k)
            .map(|i| {
                (0..k)
                    .map(|j| {
                        if i == j {
                            self.r_diag[i]
                        } else if j > i {
                            self.qr[i * cols + j]
                        } else {
                            0.0
                        }
                    })
                    .collect()
            })
            .collect()
    }
}

/// Factor `A = Q R` with Householder reflectors; see module docs.
///
/// # Errors
///
/// [`QrError::Empty`] when either dimension is zero.
pub fn qr_decompose(a: &[Vec<f64>]) -> Result<QrFactor, QrError> {
    let rows = a.len();
    let cols = a.first().map_or(0, |r| r.len());
    if rows == 0 || cols == 0 {
        return Err(QrError::Empty);
    }
    if a.iter().any(|r| r.len() != cols) {
        return Err(QrError::Ragged);
    }

    let mut qr: Vec<f64> = a.iter().flatten().copied().collect();
    let mut r_diag = vec![0.0f64; rows.min(cols)];

    for k in 0..rows.min(cols) {
        // Norm of A[k.., k].
        let mut norm_x = 0.0f64;
        for i in k..rows {
            norm_x += qr[i * cols + k] * qr[i * cols + k];
        }
        norm_x = norm_x.sqrt();
        if norm_x == 0.0 {
            r_diag[k] = 0.0;
            continue;
        }
        let x0 = qr[k * cols + k];
        let alpha = if x0 >= 0.0 { -norm_x } else { norm_x };
        r_diag[k] = alpha;

        // v = x - alpha e1, scaled so v[0] = 1 (implicit leading entry).
        let v0 = x0 - alpha;
        // Scale factor beta = 2 / (v^T v); apply Q^T = I - beta v v^T to the
        // trailing submatrix.
        let mut v_tv = v0 * v0;
        for i in (k + 1)..rows {
            v_tv += qr[i * cols + k] * qr[i * cols + k];
        }
        if v_tv > 0.0 {
            let beta = 2.0 / v_tv;
            // Position k holds v[0]; entries below hold the rest of v.
            qr[k * cols + k] = v0;
            for j in (k + 1)..cols {
                let mut dot = v0 * qr[k * cols + j];
                for i in (k + 1)..rows {
                    dot += qr[i * cols + k] * qr[i * cols + j];
                }
                let scale = beta * dot;
                qr[k * cols + j] -= scale * v0;
                for i in (k + 1)..rows {
                    qr[i * cols + j] -= scale * qr[i * cols + k];
                }
            }
        } else {
            qr[k * cols + k] = v0;
        }
    }

    // Numerical rank: standard threshold max(m, n) * eps * max|R_kk|.
    let eps = f64::EPSILON;
    let scale = r_diag.iter().fold(0.0f64, |m, &d| m.max(d.abs()));
    let tol = (rows.max(cols) as f64) * eps * scale;
    let rank = r_diag.iter().filter(|&&d| d.abs() > tol).count();

    Ok(QrFactor {
        rows,
        cols,
        qr,
        r_diag,
        rank,
    })
}

/// Apply `Q^T` (product of reflectors) in place to a length-`rows` vector.
fn apply_qt(f: &QrFactor, y: &mut [f64]) {
    let (rows, cols) = (f.rows, f.cols);
    for k in 0..rows.min(cols) {
        let v0 = f.qr[k * cols + k];
        if v0 == 0.0 && (k + 1..rows).all(|i| f.qr[i * cols + k] == 0.0) {
            continue;
        }
        let mut dot = v0 * y[k];
        for i in (k + 1)..rows {
            dot += f.qr[i * cols + k] * y[i];
        }
        // beta = 2 / (v^T v); recompute from stored v.
        let mut v_tv = v0 * v0;
        for i in (k + 1)..rows {
            v_tv += f.qr[i * cols + k] * f.qr[i * cols + k];
        }
        if v_tv == 0.0 {
            continue;
        }
        let beta = 2.0 * dot / v_tv;
        y[k] -= beta * v0;
        for i in (k + 1)..rows {
            y[i] -= beta * f.qr[i * cols + k];
        }
    }
}

/// Solve `min ||A x - b||_2` by QR (Golub & Van Loan §5.3).
///
/// `a` is `m x n` (row-major rows), `b` has length `m`.
///
/// # Errors
///
/// [`QrError::Empty`] on zero dimensions, [`QrError::Underdetermined`] when
/// `m < n`, [`QrError::RankDeficient`] when the numerical rank is below `n`.
pub fn lstsq(a: &[Vec<f64>], b: &[f64]) -> Result<Vec<f64>, QrError> {
    let f = qr_decompose(a)?;
    f.solve(b)
}
