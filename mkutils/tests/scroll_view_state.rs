#![cfg(feature = "tui")]

use mkutils::{ScrollViewState, ScrollWhen};
use std::time::{Duration, Instant};

#[test]
fn hide_time_requires_a_scroll_and_a_timeout() {
    let timeout = Duration::from_secs(1);
    let mut timed = ScrollViewState::new(ScrollWhen::Always, Some(timeout));
    assert!(timed.scroll_bar_hide_time().is_none());
    assert!(!timed.should_render_scroll_bars());

    let before_scroll = Instant::now();
    timed.scroll_down(1);
    let after_scroll = Instant::now();
    assert!((before_scroll + timeout..=after_scroll + timeout).contains(&timed.scroll_bar_hide_time().unwrap()));

    let mut persistent = ScrollViewState::new(ScrollWhen::Always, None);
    assert!(persistent.should_render_scroll_bars());
    persistent.scroll_down(1);
    assert!(persistent.scroll_bar_hide_time().is_none());
    assert!(persistent.should_render_scroll_bars());
}

#[test]
fn visibility_after_scrolling_respects_timeout_extremes() {
    let mut immediate = ScrollViewState::new(ScrollWhen::Always, Some(Duration::ZERO));
    immediate.scroll_down(1);
    assert!(!immediate.should_render_scroll_bars());

    let mut long_lived = ScrollViewState::new(ScrollWhen::Always, Some(Duration::MAX));
    long_lived.scroll_down(1);
    assert!(long_lived.should_render_scroll_bars());
}
