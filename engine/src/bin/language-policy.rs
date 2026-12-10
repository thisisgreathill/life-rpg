use std::process::{Command, ExitCode};

fn forbidden(path: &str) -> bool {
    let path = path.to_ascii_lowercase();
    [".js", ".jsx", ".mjs", ".cjs", ".ts", ".tsx", ".mts", ".cts"]
        .iter()
        .any(|ext| path.ends_with(*ext))
}

fn main() -> ExitCode {
    let args: Vec<_> = std::env::args().collect();
    if args.len() != 3 {
        eprintln!("usage: language-policy BASE HEAD");
        return ExitCode::FAILURE;
    }
    let ancestor = Command::new("git")
        .args(["merge-base", "--is-ancestor", &args[1], &args[2]])
        .status();
    if !matches!(ancestor, Ok(status) if status.success()) {
        eprintln!("policy base must be an ancestor of head");
        return ExitCode::FAILURE;
    }
    let output = Command::new("git")
        .args([
            "diff",
            "--name-only",
            "-z",
            "--no-renames",
            "--diff-filter=ACMRT",
            &args[1],
            &args[2],
            "--",
        ])
        .output();
    let Ok(output) = output else {
        eprintln!("could not execute git diff");
        return ExitCode::FAILURE;
    };
    if !output.status.success() {
        eprintln!("git diff failed");
        return ExitCode::FAILURE;
    }
    let mut violations = 0;
    for path in output.stdout.split(|byte| *byte == 0) {
        if forbidden(&String::from_utf8_lossy(path)) {
            eprintln!("forbidden JS/TS change: {}", String::from_utf8_lossy(path));
            violations += 1;
        }
    }
    if violations > 0 {
        return ExitCode::FAILURE;
    }
    println!("language policy passed");
    ExitCode::SUCCESS
}

#[cfg(test)]
mod tests {
    use super::forbidden;

    #[test]
    fn rejects_new_script_extensions() {
        for path in ["city.js", "x.TS", "test.mjs", "src/foo.tsx", "x.cts"] {
            assert!(forbidden(path));
        }
        for path in ["engine/src/lib.rs", "main.go", "data.json", "index.html"] {
            assert!(!forbidden(path));
        }
    }
}
