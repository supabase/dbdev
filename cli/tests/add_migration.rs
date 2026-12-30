use std::fs;
use std::process::Command;

fn generate_migration(files: &[(&str, &str)]) -> String {
    let package_dir = tempfile::tempdir().unwrap();
    let output_dir = tempfile::tempdir().unwrap();
    for (name, body) in files {
        fs::write(package_dir.path().join(name), body).unwrap();
    }

    let output = Command::new(env!("CARGO_BIN_EXE_dbdev"))
        .arg("add")
        .arg("--output-path")
        .arg(output_dir.path())
        .arg("path")
        .arg("--directory")
        .arg(package_dir.path())
        .output()
        .unwrap();
    assert!(output.status.success(), "{output:?}");

    let migration = fs::read_dir(output_dir.path())
        .unwrap()
        .next()
        .unwrap()
        .unwrap();
    fs::read_to_string(migration.path()).unwrap()
}

#[test]
fn header_separator_does_not_swallow_the_first_statement() {
    let migration = generate_migration(&[
        (
            "myext.control",
            "comment = 'test'\ndefault_version = '1.0.0'\nrelocatable = false\n",
        ),
        ("myext--1.0.0--1.1.0.sql", "select 1;"),
    ]);

    assert!(
        migration
            .lines()
            .any(|line| line.starts_with("select pgtle.install_update_path(")),
        "statement is on a comment line: {migration}"
    );
}
