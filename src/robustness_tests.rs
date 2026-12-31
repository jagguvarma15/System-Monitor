use super::*;

fn bar_len(usage: f32) -> usize {
    let bar = create_progress_bar(usage, 70.0, 90.0, true);
    // Only count the bar itself, not the percentage after it.
    let bar = bar.split("] ").next().unwrap();
    bar.matches('#').count() + bar.matches('-').count()
}

#[test]
fn progress_bar_handles_out_of_range_usage() {
    for usage in [-5.0, 0.0, 50.0, 100.0, 150.0, f32::NAN, f32::INFINITY] {
        assert_eq!(bar_len(usage), 20, "usage {usage}");
    }
}

#[test]
fn disk_used_space_never_underflows() {
    assert_eq!(disk_used_space(100, 40), 60);
    assert_eq!(disk_used_space(100, 150), 0);
}

#[test]
fn sorting_with_nan_cpu_does_not_panic() {
    let mut usages = [1.0_f32, f32::NAN, 3.0];
    usages.sort_by(|a, b| b.total_cmp(a));
    assert_eq!(usages.len(), 3);
}

#[test]
fn refresh_interval_is_at_least_one_second() {
    let mut config = Config::default();
    config.general.refresh_interval = 0;
    assert_eq!(refresh_interval(&config), Duration::from_secs(1));
}
