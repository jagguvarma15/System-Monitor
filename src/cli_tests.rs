use super::*;

#[test]
fn log_file_flag_is_optional() {
    let cli = Cli::parse_from(["system-monitor"]);
    assert!(cli.log_file.is_none());
    let cli = Cli::parse_from(["system-monitor", "--log-file", "alerts.log", "--quiet"]);
    assert_eq!(cli.log_file.as_deref(), Some("alerts.log"));
    assert!(cli.quiet);
}

#[test]
fn quiet_is_not_written_to_the_config_file() {
    let config = Config {
        quiet: true,
        ..Config::default()
    };
    let text = toml::to_string_pretty(&config).unwrap();
    assert!(!text.contains("quiet"));
    let parsed: Config = toml::from_str(&text).unwrap();
    assert!(!parsed.quiet);
}

#[test]
fn quiet_alert_line_strips_control_characters() {
    let line = quiet_alert_line("Disk /mnt/x\x1b[2J\x1b]0;owned\x07 is high");
    assert!(!line.chars().any(|c| c.is_control()));
    assert_eq!(line, "ALERT: Disk /mnt/x?[2J?]0;owned? is high");
}
