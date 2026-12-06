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
