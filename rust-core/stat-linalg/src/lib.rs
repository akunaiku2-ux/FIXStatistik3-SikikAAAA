//! Pure-Rust linear algebra for StatForge.
//!
//! The walking skeleton needs one dependable capability: least squares via
//! Householder QR (B.5 forbids normal equations for regression). C-003 extends
//! this crate with SVD, Cholesky, and eigen decompositions; the public surface
//! introduced here stays stable.

mod qr;

pub use qr::{lstsq, qr_decompose, QrError, QrFactor};
