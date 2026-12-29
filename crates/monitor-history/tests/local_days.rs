use monitor_history::{Resolution, Span, TimeRange};

#[test]
fn local_day_buckets_cross_utc_midnight_at_the_supplied_offset() {
    let day = 86_400;
    let offset = 5 * 3600 + 1800;
    let midnight = 20_000 * day - i64::from(offset);
    let now = midnight + 900;
    assert_eq!(Span::today(now, offset), Span::new(midnight, now));
    assert_eq!(
        Span::last_7_days(now, offset),
        Span::new(midnight - 6 * day, now)
    );
    assert_eq!(Span::today(0, -3600), Span::new(-23 * 3600, 0));
    assert_eq!(
        TimeRange::Custom(Span::today(now, offset)).span(now + day),
        Span::new(midnight, now)
    );
}

#[test]
fn the_resolution_changes_only_after_each_tier_limit() {
    for (limit, at, after) in [
        (3 * 3600, Resolution::Minute, Resolution::FiveMinutes),
        (48 * 3600, Resolution::FiveMinutes, Resolution::Hour),
        (90 * 86_400, Resolution::Hour, Resolution::Week),
    ] {
        assert_eq!(Span::new(10, 10 + limit).resolution(), at);
        assert_eq!(Span::new(10, 11 + limit).resolution(), after);
    }
}
