//! Minimal real Cargo workspace for validating developer dispatch options.

#[cfg(test)]
mod tests {
    #[test]
    fn workspace_runs() {
        assert_eq!(concat!("dispatch", "-smoke"), "dispatch-smoke");
    }

    #[cfg(feature = "probe")]
    #[test]
    fn dispatch_selects_feature() {
        assert!(cfg!(feature = "probe"));
    }
}
