use super::*;
use std::os::unix::fs::{symlink, PermissionsExt};

fn temp_dir(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("system-monitor-test-{}-{}", name, process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

#[test]
fn log_does_not_follow_a_symlink() {
    let dir = temp_dir("symlink");
    let target = dir.join("target.txt");
    fs::write(&target, "original\n").unwrap();
    let log = dir.join("system_monitor.log");
    symlink(&target, &log).unwrap();

    assert!(append_to_log(&log, "[time] ALERT: x\n").is_err());
    assert_eq!(fs::read_to_string(&target).unwrap(), "original\n");
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn log_is_created_owner_only() {
    let dir = temp_dir("mode");
    let log = dir.join("logs").join("system_monitor.log");
    append_to_log(&log, "[time] ALERT: x\n").unwrap();
    let mode = fs::metadata(&log).unwrap().permissions().mode();
    assert_eq!(mode & 0o777, 0o600);
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn config_writable_by_others_is_refused() {
    let dir = temp_dir("config");
    let path = dir.join("config.toml");
    write_sample_config(&path, false).unwrap();
    assert!(read_config(&path).unwrap().is_some());

    fs::set_permissions(&path, fs::Permissions::from_mode(0o666)).unwrap();
    assert!(read_config(&path).is_err());
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn missing_config_is_not_an_error() {
    let dir = temp_dir("missing");
    assert!(read_config(&dir.join("none.toml")).unwrap().is_none());
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn generate_config_does_not_overwrite_without_force() {
    let dir = temp_dir("generate");
    let path = dir.join("config.toml");
    fs::write(&path, "keep me").unwrap();
    let err = write_sample_config(&path, false).unwrap_err();
    assert_eq!(err.kind(), std::io::ErrorKind::AlreadyExists);
    assert_eq!(fs::read_to_string(&path).unwrap(), "keep me");

    write_sample_config(&path, true).unwrap();
    assert!(fs::read_to_string(&path).unwrap().contains("[general]"));
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn generate_config_does_not_follow_a_symlink() {
    let dir = temp_dir("generate-symlink");
    let target = dir.join("target.txt");
    fs::write(&target, "original").unwrap();
    let path = dir.join("config.toml");
    symlink(&target, &path).unwrap();
    assert!(write_sample_config(&path, false).is_err());
    assert!(write_sample_config(&path, true).is_err());
    assert_eq!(fs::read_to_string(&target).unwrap(), "original");
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn generate_config_force_makes_an_existing_file_owner_only() {
    let dir = temp_dir("force-mode");
    let path = dir.join("config.toml");
    fs::write(&path, "old").unwrap();
    fs::set_permissions(&path, fs::Permissions::from_mode(0o644)).unwrap();

    write_sample_config(&path, true).unwrap();
    let mode = fs::metadata(&path).unwrap().permissions().mode() & 0o777;
    assert_eq!(mode, 0o600);
    fs::remove_dir_all(&dir).unwrap();
}
