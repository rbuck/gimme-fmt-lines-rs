use std::process::Command;

#[test]
fn version_options_report_package_version() {
    for option in ["--version", "-V"] {
        let output = Command::new(env!("CARGO_BIN_EXE_gimmelines"))
            .args([option, "nonexistent-version-test-path.rs"])
            .output()
            .expect("run gimmelines");
        assert!(output.status.success());
        assert!(output.stderr.is_empty());
        assert_eq!(
            String::from_utf8(output.stdout).unwrap(),
            format!("gimmelines {}\n", env!("CARGO_PKG_VERSION"))
        );
    }
}

#[test]
fn help_documents_version_options() {
    let output = Command::new(env!("CARGO_BIN_EXE_gimmelines"))
        .arg("--help")
        .output()
        .expect("run gimmelines");
    assert!(output.status.success());
    let help = String::from_utf8(output.stdout).unwrap();
    assert!(help.contains("--version"));
    assert!(help.contains("-V"));
}
