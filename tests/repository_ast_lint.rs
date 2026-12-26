#[test]
fn repository_ast_lint() {
    katana_ast_lint::KatanaAstLint::from_workspace().assert_clean();
}

#[test]
fn shared_ast_gate_detects_file_and_function_length() {
    use katana_ast_lint::KatanaAstLint;
    use katana_ast_lint::config::KalConfig;

    let fixture = tempfile::tempdir().unwrap();
    let tests = fixture.path().join("tests");
    std::fs::create_dir(&tests).unwrap();
    for count in [200, 201] {
        let source = format!("#[cfg(test)]\nmod cases {{\n{}}}\n", "\n".repeat(count - 3));
        std::fs::write(tests.join(format!("case_{count}.rs")), source).unwrap();
    }
    std::fs::write(
        fixture.path().join("source.rs"),
        format!("fn long() {{\n{}}}\n", "\n".repeat(30)),
    )
    .unwrap();
    let config = KalConfig {
        source_roots: vec![fixture.path().to_path_buf()],
        ..Default::default()
    };
    let violations = KatanaAstLint::with_config(config).violations();
    assert_eq!(violations.len(), 2);
    assert!(
        violations
            .iter()
            .any(|v| v.file.ends_with("case_201.rs") && v.message.contains("current: 201"))
    );
    assert!(violations.iter().any(|v| v.message.contains("`long`")));
}
