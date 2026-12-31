use super::*;

#[test]
fn sanitize_removes_escape_sequences() {
    let name = "evil\x1b]52;c;aGk=\x07\x1b[2Jname";
    let clean = sanitize(name);
    assert!(!clean.chars().any(|c| c.is_control()));
    assert_eq!(clean, "evil?]52;c;aGk=??[2Jname");
}

#[test]
fn sanitize_removes_newlines_so_log_lines_cannot_be_forged() {
    let mount = "/mnt/x\n[2025-01-01 00:00:00] ALERT: fake";
    assert!(!sanitize(mount).contains('\n'));
}

#[test]
fn sanitize_removes_bidi_controls() {
    assert_eq!(sanitize("a\u{202E}b\u{2066}c"), "a?b?c");
}

#[test]
fn sanitize_keeps_ordinary_text() {
    assert_eq!(sanitize("/Volumes/Data disk é"), "/Volumes/Data disk é");
}

#[test]
fn sanitize_cleans_os_name_and_hostname() {
    // On macOS the hostname can come from the network (DHCP or mDNS).
    let hostname = "host\x1b]0;owned\x07.local";
    assert_eq!(sanitize(hostname), "host?]0;owned?.local");
}
