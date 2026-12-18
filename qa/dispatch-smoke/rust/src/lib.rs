//! Minimal real Cargo workspace for validating developer dispatch options.

#[cfg(test)]
mod tests {
    #[test]
    fn dispatch_selects_feature() {
        assert!(cfg!(feature = "probe"));
    }
}
