//! Verify oracle dispatch argument plumbing without generating oracle data.

fn parse_args<I>(mut args: I) -> Result<(String, Option<String>), String>
where
    I: Iterator<Item = String>,
{
    let mut profile = None;
    let mut method = None;
    while let Some(option) = args.next() {
        let value = args.next().ok_or_else(|| format!("missing value for {option}"))?;
        match option.as_str() {
            "--profile" if profile.is_none() => profile = Some(value),
            "--method" if method.is_none() && !value.is_empty() => method = Some(value),
            _ => return Err(format!("invalid or duplicate option: {option}")),
        }
    }
    let profile = profile.ok_or("profile is required")?;
    if profile != "fast" && profile != "full" {
        return Err(format!("invalid profile: {profile}"));
    }
    Ok((profile, method))
}

fn main() {
    match parse_args(std::env::args().skip(1)) {
        Ok((profile, method)) => {
            println!("profile={profile}");
            println!("method={}", method.as_deref().unwrap_or("(all)"));
        }
        Err(error) => {
            eprintln!("{error}");
            std::process::exit(2);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::parse_args;

    fn parse(args: &[&str]) -> Result<(String, Option<String>), String> {
        parse_args(args.iter().map(|arg| (*arg).to_owned()))
    }

    #[test]
    fn accepts_profile_and_method() {
        assert_eq!(
            parse(&["--profile", "fast", "--method", "descriptives.mean"]),
            Ok(("fast".into(), Some("descriptives.mean".into())))
        );
    }

    #[test]
    fn rejects_missing_invalid_or_duplicate_options() {
        for args in [
            vec![],
            vec!["--profile", "bad"],
            vec!["--profile"],
            vec!["--profile", "full", "--method", ""],
            vec!["--profile", "full", "--profile", "fast"],
            vec!["--profile", "fast", "--unknown", "x"],
        ] {
            assert!(parse(&args).is_err(), "unexpected acceptance: {args:?}");
        }
    }
}
