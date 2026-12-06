use gimmelines::format;

fn check(input: &str, expected: &str) {
    let output = format(input).unwrap();
    assert_eq!(output, expected);
    assert_eq!(format(&output).unwrap(), output);
}

#[test]
fn free_functions() {
    check("fn a() {}\nfn b() {}\n", "fn a() {}\n\nfn b() {}\n");
}

#[test]
fn comments_and_attributes() {
    check(
        "fn a() {} // trailing\n/// Docs\n#[inline]\nfn b() {}\n",
        "fn a() {} // trailing\n\n/// Docs\n#[inline]\nfn b() {}\n",
    );
}

#[test]
fn methods_and_trait_signatures() {
    check(
        "trait T {\n    fn a();\n    fn b();\n}\nimpl T for S {\n    fn a() {}\n    fn b() {}\n}\n",
        "trait T {\n    fn a();\n\n    fn b();\n}\nimpl T for S {\n    fn a() {}\n\n    fn b() {}\n}\n",
    );
}

#[test]
fn nested_functions() {
    check(
        "fn outer() {\n    fn a() {}\n    fn b() {}\n}\n",
        "fn outer() {\n    fn a() {}\n\n    fn b() {}\n}\n",
    );
}

#[test]
fn crlf() {
    check(
        "fn a() {}\r\nfn b() {}\r\n",
        "fn a() {}\r\n\r\nfn b() {}\r\n",
    );
}

#[test]
fn unchanged() {
    let source = "fn a() {\n    let s = \"fn x() {}\";\n    let t = 1;\n}\n\n\nfn b() {}\nstruct S;\nfn c() {}\n";
    check(source, source);
}

#[test]
fn invalid_source() {
    assert!(format("fn broken( {").is_err());
}

#[test]
fn comment_spacing_regression() {
    check(
        "fn a() {}\nfn b() {}\n// comment\nfn c() {}\n\nfn d() {}\nfn e() {}\n\n// comment\n\nfn f() {}\n",
        "fn a() {}\n\nfn b() {}\n\n// comment\nfn c() {}\n\nfn d() {}\n\nfn e() {}\n\n// comment\n\nfn f() {}\n",
    );
}

// Each pair is already rustfmt-formatted apart from the missing blank line.
const DECLARATION_PAIRS: &[(&str, &str)] = &[
    ("fn outcome() {}", "impl Worker {}"),
    ("pub struct Snapshot {}", "impl Snapshot {}"),
    ("pub enum Error {}", "impl fmt::Display for Error {}"),
    (
        "impl fmt::Display for Error {}",
        "impl std::error::Error for Error {}",
    ),
    ("impl Calculator {}", "impl Drop for Calculator {}"),
    (
        "impl KeyOperands for Key {}",
        "#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]\npub enum Prefix {\n    #[default]\n    None,\n}",
    ),
    ("enum First {}", "enum Second {}"),
];

#[test]
fn declaration_spacing() {
    for &(first, second) in DECLARATION_PAIRS {
        let input = format!("{first}\n{second}\n");
        let expected = format!("{first}\n\n{second}\n");
        check(&input, &expected);
        check(&expected, &expected);
        let extra = format!("{first}\n\n\n{second}\n");
        check(&extra, &extra);
    }
}

#[test]
fn declaration_comments_and_crlf() {
    check(
        "struct S {} // trailing\r\n/// Docs\r\n#[allow(dead_code)]\r\nimpl S {}\r\n",
        "struct S {} // trailing\r\n\r\n/// Docs\r\n#[allow(dead_code)]\r\nimpl S {}\r\n",
    );
}

#[test]
fn unapproved_pairs_and_scope_boundaries() {
    let source =
        "struct S {}\nenum E {}\nfn a() {}\nstruct T {}\nstruct U {}\nimpl U {}\nfn b() {}\n";
    let expected =
        "struct S {}\nenum E {}\nfn a() {}\nstruct T {}\nstruct U {}\n\nimpl U {}\nfn b() {}\n";
    check(source, expected);
    let source = "mod m {\n    enum E {}\n}\nimpl S {}\n";
    check(source, source);
}

#[test]
fn rustfmt_preserves_declaration_spacing() {
    use std::io::Write;
    use std::process::{Command, Stdio};

    for &(first, second) in DECLARATION_PAIRS {
        let input = format!("{first}\n{second}\n");
        let expected = format(&input).unwrap();
        let mut child = Command::new("rustfmt")
            .args(["--edition", "2024", "--emit", "stdout"])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .expect("rustfmt must be installed for compatibility tests");
        child
            .stdin
            .take()
            .unwrap()
            .write_all(expected.as_bytes())
            .unwrap();
        let output = child.wait_with_output().unwrap();
        assert!(output.status.success());
        assert_eq!(String::from_utf8(output.stdout).unwrap(), expected);
    }
}
