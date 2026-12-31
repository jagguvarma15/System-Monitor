use super::*;

#[test]
fn default_config_round_trips_through_toml() {
    let text = toml::to_string_pretty(&Config::default()).unwrap();
    let parsed: Config = toml::from_str(&text).unwrap();
    assert_eq!(parsed.general.refresh_interval, 30);
    assert_eq!(parsed.thresholds.cpu_critical, 90.0);
}

#[test]
fn usage_colors_follow_thresholds() {
    assert_eq!(get_usage_color(10.0, 70.0, 90.0, true), Color::Green);
    assert_eq!(get_usage_color(75.0, 70.0, 90.0, true), Color::Yellow);
    assert_eq!(get_usage_color(95.0, 70.0, 90.0, true), Color::Red);
    assert_eq!(get_usage_color(95.0, 70.0, 90.0, false), Color::White);
}
