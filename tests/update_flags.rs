//! The Debian build keeps the upstream updater disabled.

use std::path::Path;
use std::process::{Command, Output};

/// Runs the built executable with every per-user location inside `home`.
fn zapreallyfast(home: &Path, arguments: &[&str]) -> Output {
    let mut command = Command::new(env!("CARGO_BIN_EXE_zapreallyfast"));
    command.args(arguments).env_remove("RUST_LOG");
    for variable in [
        "HOME",
        "USERPROFILE",
        "APPDATA",
        "LOCALAPPDATA",
        "XDG_CONFIG_HOME",
        "XDG_DATA_HOME",
        "XDG_STATE_HOME",
        "XDG_CACHE_HOME",
        "XDG_RUNTIME_DIR",
    ] {
        command.env(variable, home);
    }
    command.output().expect("the zapreallyfast executable runs")
}

fn entries(directory: &Path) -> Vec<String> {
    std::fs::read_dir(directory)
        .unwrap()
        .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
        .collect()
}

#[test]
fn update_flags_are_rejected_before_creating_user_data() {
    let home = tempfile::tempdir().unwrap();
    let job = home.path().join("missing").join("handoff.json");
    for flag in ["--apply-update", "--update-receipt", "--update-error"] {
        let output = zapreallyfast(home.path(), &[flag, job.to_str().unwrap()]);
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert_eq!(output.status.code(), Some(2), "{flag}: {stderr}");
        assert_eq!(entries(home.path()), Vec::<String>::new());
    }
}

#[test]
fn version_uses_the_new_binary_name() {
    let home = tempfile::tempdir().unwrap();
    let output = zapreallyfast(home.path(), &["--version"]);
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(output.status.success(), "stderr: {stderr}");
    assert_eq!(
        stdout.trim(),
        format!("zapreallyfast {}", env!("CARGO_PKG_VERSION"))
    );
    assert_eq!(entries(home.path()), Vec::<String>::new());
}
