#![cfg(feature = "tui")]

use mkutils::{PointUsize, ScrollView, ScrollViewState, ScrollWhen};
use ratatui::{Frame, Terminal, backend::TestBackend, layout::Rect};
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

#[test]
fn render_returns_hide_time_only_for_a_visible_timed_bar() {
    struct View(ScrollViewState);

    impl ScrollView for View {
        fn scroll_view_state(&self) -> &ScrollViewState {
            &self.0
        }

        fn scroll_view_state_mut(&mut self) -> &mut ScrollViewState {
            &mut self.0
        }

        fn render_content(&self, _: &mut Frame, _: Rect) {}
    }

    let mut view = View(ScrollViewState::new(
        ScrollWhen::ForLargeContent,
        Some(Duration::from_secs(60)),
    ));
    view.0.set_latest_content_size(PointUsize::new(8, 8));
    let mut terminal = Terminal::new(TestBackend::new(8, 8)).unwrap();
    terminal
        .draw(|frame| {
            let small = Rect::new(0, 0, 4, 4);
            assert!(view.render(frame, small).is_none());
            view.0.scroll_down(1);
            let hide_time = view.0.scroll_bar_hide_time().unwrap();
            assert_eq!(view.render(frame, small), Some(hide_time));
            assert!(view.render(frame, frame.area()).is_none());
            assert!(view.render(frame, Rect::default()).is_none());
        })
        .unwrap();
}
