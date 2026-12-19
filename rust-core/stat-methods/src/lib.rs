//! Statistical method engines for StatForge.
//!
//! Each registry method id from A.8 gets its own module under the matching
//! category path (for example `general/descriptives/explore.rs` for
//! `general.descriptives.explore`). Modules never share method logic; the
//! only shared code is [`special`], which holds textbook special functions
//! (normal CDF and quantile, chi-square and Student-t tails) that contain
//! no method-specific behaviour.
//!
//! ```
//! use stat_methods::general::descriptives::explore::{explore, ExploreOptions};
//!
//! let values = [Some(1.0), Some(2.0), Some(3.0), Some(4.0)];
//! let out = explore(&values, &ExploreOptions::default()).unwrap();
//! assert_eq!(out.stats.n_valid, 4);
//! assert!((out.stats.mean - 2.5).abs() < 1e-12);
//! ```

pub mod general;
pub mod special;
