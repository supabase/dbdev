use std::fs;
use std::io::{Read, Write};
use std::net::TcpListener;
use std::process::Command;
use std::sync::{Arc, Mutex};
use std::thread;

#[test]
fn package_without_install_script_is_rejected_before_anything_is_published() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    let requested = Arc::new(Mutex::new(Vec::<String>::new()));
    let seen = Arc::clone(&requested);
    thread::spawn(move || {
        for stream in listener.incoming() {
            let mut stream = stream.unwrap();
            let mut buf = [0u8; 8192];
            let n = stream.read(&mut buf).unwrap();
            let request = String::from_utf8_lossy(&buf[..n]);
            let path = request.split_whitespace().nth(1).unwrap_or("").to_string();
            seen.lock().unwrap().push(path);
            let body = "\"jwt\"";
            write!(
                stream,
                "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                body.len()
            )
            .unwrap();
        }
    });

    let home = tempfile::tempdir().unwrap();
    let dbdev_dir = home.path().join(".dbdev");
    fs::create_dir(&dbdev_dir).unwrap();
    fs::write(
        dbdev_dir.join("config.toml"),
        format!(
            "[registries.fake]\nbase_url = \"http://127.0.0.1:{port}\"\napi_key = \"key\"\n\n[registry]\ndefault = \"fake\"\n"
        ),
    )
    .unwrap();
    fs::write(
        dbdev_dir.join("credentials.toml"),
        "[registries.fake]\ntoken = \"token\"\n",
    )
    .unwrap();

    let package_dir = tempfile::tempdir().unwrap();
    for (name, body) in [
        (
            "myext.control",
            "comment = 'test'\ndefault_version = '1.0.0'\nrelocatable = false\n",
        ),
        ("README.md", "# myext"),
        ("myext--1.0.0--1.1.0.sql", "select 1;"),
    ] {
        fs::write(package_dir.path().join(name), body).unwrap();
    }

    let output = Command::new(env!("CARGO_BIN_EXE_dbdev"))
        .env("HOME", home.path())
        .env("NO_PROXY", "127.0.0.1")
        .arg("publish")
        .arg("--path")
        .arg(package_dir.path())
        .arg("--registry-name")
        .arg("fake")
        .output()
        .unwrap();

    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(!output.status.success());
    assert!(stderr.contains("No valid script file"), "{stderr}");
    let requested = requested.lock().unwrap();
    assert!(
        requested
            .iter()
            .any(|p| p.ends_with("/redeem_access_token")),
        "fake registry was not reached: {requested:?}"
    );
    assert!(
        !requested.iter().any(|p| p.ends_with("/publish_package")),
        "package properties were published: {requested:?}"
    );
}
