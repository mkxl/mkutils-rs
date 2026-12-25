#![cfg(feature = "tui")]

use crossterm::event::MouseEventKind;
use mkutils::{Axis, Direction, PointUsize, ScrollCountType, ScrollView, ScrollViewState, ScrollWhen, Transpose};
use ratatui::{
    Frame, Terminal,
    backend::TestBackend,
    layout::{Direction as LayoutDirection, Rect},
};
use std::time::{Duration, Instant};

fn scrollable_state() -> ScrollViewState {
    let mut state = ScrollViewState::new(ScrollWhen::ForLargeContent, Some(Duration::from_secs(60)));
    state.set_latest_sizes(PointUsize::new(100, 80), PointUsize::new(12, 7));
    state
}

#[test]
fn axes_select_transpose_and_convert_by_dimension() {
    let mut point = PointUsize::new(2, 3);
    assert_eq!(*point.get(Axis::Horizontal), 2);
    *point.get_mut(Axis::Vertical) = 5;
    assert_eq!(point, PointUsize::new(2, 5));

    assert!(matches!(Axis::Horizontal.to_transpose(), Axis::Vertical));
    assert!(matches!(Axis::Vertical.to_transpose(), Axis::Horizontal));
    assert_eq!(LayoutDirection::from(Axis::Horizontal), LayoutDirection::Horizontal);
    assert_eq!(LayoutDirection::from(Axis::Vertical), LayoutDirection::Vertical);
}

#[test]
fn scroll_moves_only_the_selected_axis() {
    use Direction::{Down, Left, Right, Up};

    let mut state = scrollable_state();
    state.scroll(Right, 20);
    state.scroll(Down, 10);
    for (direction, (x, y)) in [(Left, (15, 10)), (Up, (15, 5)), (Right, (20, 5)), (Down, (20, 10))] {
        state.scroll(direction, 5);
        assert_eq!(state.scroll_offset(), PointUsize::new(x, y));
    }
}

#[test]
fn page_scroll_uses_the_viewport_dimension() {
    let mut state = scrollable_state();
    state.scroll(Direction::Right, ScrollCountType::PageSize);
    assert_eq!(state.scroll_offset(), PointUsize::new(12, 0));
    state.scroll(Direction::Down, ScrollCountType::PageSize);
    assert_eq!(state.scroll_offset(), PointUsize::new(12, 7));
}

#[test]
fn clamped_and_zero_scrolls_set_the_deadline() {
    for (direction, count, expected_x) in [
        (Direction::Right, usize::MAX, 88),
        (Direction::Right, 0, 0),
        (Direction::Left, 1, 0),
    ] {
        let mut state = scrollable_state();
        assert!(state.scroll_bar_hide_time().is_none());
        state.scroll(direction, count);
        assert_eq!(state.scroll_offset(), PointUsize::new(expected_x, 0));
        assert!(state.scroll_bar_hide_time().is_some());
    }
}

#[test]
fn scroll_along_axis_uses_the_step_for_the_direction() {
    use Direction::{Down, Left, Right, Up};

    let mut state = scrollable_state();
    for (direction, (x, y)) in [(Right, (1, 0)), (Down, (1, 4)), (Left, (0, 4)), (Up, (0, 0))] {
        state.scroll_along_axis(direction, PointUsize::new(1, 4));
        assert_eq!(state.scroll_offset(), PointUsize::new(x, y));
    }
}

#[test]
fn wheel_events_map_to_scroll_directions() {
    use Direction::{Down, Left, Right, Up};

    for (kind, expected) in [
        (MouseEventKind::ScrollLeft, Some(Left)),
        (MouseEventKind::ScrollRight, Some(Right)),
        (MouseEventKind::ScrollUp, Some(Up)),
        (MouseEventKind::ScrollDown, Some(Down)),
        (MouseEventKind::Moved, None),
    ] {
        assert_eq!(Direction::from_mouse_event_kind(kind), expected);
    }
}

#[test]
fn hide_time_requires_a_scroll_and_a_timeout() {
    let timeout = Duration::from_secs(1);
    let mut timed = ScrollViewState::new(ScrollWhen::Always, Some(timeout));
    assert!(timed.scroll_bar_hide_time().is_none());
    assert!(!timed.should_render_scroll_bars());

    let before_scroll = Instant::now();
    timed.scroll(Direction::Down, 1);
    let after_scroll = Instant::now();
    assert!((before_scroll + timeout..=after_scroll + timeout).contains(&timed.scroll_bar_hide_time().unwrap()));

    let mut persistent = ScrollViewState::new(ScrollWhen::Always, None);
    assert!(persistent.should_render_scroll_bars());
    persistent.scroll(Direction::Down, 1);
    assert!(persistent.scroll_bar_hide_time().is_none());
    assert!(persistent.should_render_scroll_bars());
}

#[test]
fn visibility_after_scrolling_respects_timeout_extremes() {
    let mut immediate = ScrollViewState::new(ScrollWhen::Always, Some(Duration::ZERO));
    immediate.scroll(Direction::Down, 1);
    assert!(!immediate.should_render_scroll_bars());

    let mut long_lived = ScrollViewState::new(ScrollWhen::Always, Some(Duration::MAX));
    long_lived.scroll(Direction::Down, 1);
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
            view.0.scroll(Direction::Down, 1);
            let hide_time = view.0.scroll_bar_hide_time().unwrap();
            assert_eq!(view.render(frame, small), Some(hide_time));
            assert!(view.render(frame, frame.area()).is_none());
            assert!(view.render(frame, Rect::default()).is_none());
        })
        .unwrap();
}
