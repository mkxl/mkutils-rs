#![cfg(feature = "tui")]

use crossterm::event::MouseEventKind;
use mkutils::{
    Axis, Direction, PointUsize, ScrollCountType, ScrollSizeSet, ScrollView, ScrollViewState, ScrollWhen, Transpose,
};
use ratatui::{
    Frame, Terminal,
    backend::TestBackend,
    layout::{Direction as LayoutDirection, Rect},
    symbols::line::{THICK_HORIZONTAL, THICK_VERTICAL},
};
use std::time::{Duration, Instant};

fn scrollable_state() -> ScrollViewState {
    let mut state = ScrollViewState::new(ScrollWhen::ForLargeContent, Some(Duration::from_secs(60)));
    state.set_latest_scroll_sizes(ScrollSizeSet::new(PointUsize::new(100, 80), PointUsize::new(12, 7)));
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

struct MeasuredView {
    state: ScrollViewState,
    content: PointUsize,
    visible: PointUsize,
}

impl ScrollView for MeasuredView {
    fn scroll_view_state(&self) -> &ScrollViewState {
        &self.state
    }

    fn scroll_view_state_mut(&mut self) -> &mut ScrollViewState {
        &mut self.state
    }

    fn render_content(&self, _: &mut Frame, _: Rect) {}

    fn get_latest_scroll_sizes(&self, _: Rect) -> ScrollSizeSet {
        ScrollSizeSet::new(self.content, self.visible)
    }
}

fn draw(view: &mut impl ScrollView, terminal: &mut Terminal<TestBackend>, area: Rect) -> Option<Instant> {
    let mut deadline = None;
    terminal.draw(|frame| deadline = view.render(frame, area)).unwrap();
    deadline
}

fn assert_only_thumb(terminal: &Terminal<TestBackend>, thumb: Rect, symbol: &str) {
    let buffer = terminal.backend().buffer();
    for position in buffer.area.positions() {
        let expected = if thumb.contains(position) { symbol } else { " " };
        assert_eq!(buffer[position].symbol(), expected, "at {position:?}");
    }
}

#[test]
fn render_returns_hide_time_only_for_a_visible_timed_bar() {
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

#[test]
fn measured_scroll_uses_logical_steps_and_paints_the_physical_track() {
    for (direction, symbol) in [(Direction::Down, THICK_VERTICAL), (Direction::Right, THICK_HORIZONTAL)] {
        let orient_point = |point: PointUsize| match direction.axis() {
            Axis::Vertical => point,
            Axis::Horizontal => point.to_transpose(),
        };
        let orient_rect = |rect: Rect| match direction.axis() {
            Axis::Vertical => rect,
            Axis::Horizontal => rect.to_transpose(),
        };
        let mut view = MeasuredView {
            state: ScrollViewState::new(ScrollWhen::ForLargeContent, None),
            content: orient_point(PointUsize::new(1, 5)),
            visible: orient_point(PointUsize::new(1, 2)),
        };
        let mut terminal = Terminal::new(TestBackend::new(15, 15)).unwrap();
        let track = orient_rect(Rect::new(2, 3, 4, 10));
        draw(&mut view, &mut terminal, track);
        assert_eq!(view.state.max_scroll_offset(), orient_point(PointUsize::new(0, 3)));
        assert_only_thumb(&terminal, orient_rect(Rect::new(5, 3, 1, 4)), symbol);

        for (step, offset, start) in [(ScrollCountType::Fixed(1), 1, 5), (ScrollCountType::PageSize, 3, 9)] {
            view.state.scroll(direction, step);
            draw(&mut view, &mut terminal, track);
            assert_eq!(view.state.scroll_offset(), orient_point(PointUsize::new(0, offset)));
            assert_only_thumb(&terminal, orient_rect(Rect::new(5, start, 1, 4)), symbol);
        }
        // A page from the end moves two units even when there is room to move three.
        view.state.scroll(
            match direction.axis() {
                Axis::Vertical => Direction::Up,
                Axis::Horizontal => Direction::Left,
            },
            ScrollCountType::PageSize,
        );
        assert_eq!(view.state.scroll_offset(), orient_point(PointUsize::new(0, 1)));
    }
}

#[test]
fn render_clamps_against_the_new_content_and_viewport_together() {
    let mut view = MeasuredView {
        state: ScrollViewState::new(ScrollWhen::ForLargeContent, None),
        content: PointUsize::new(1, 12),
        visible: PointUsize::new(1, 5),
    };
    let mut terminal = Terminal::new(TestBackend::new(8, 8)).unwrap();
    let area = Rect::new(0, 0, 8, 8);
    draw(&mut view, &mut terminal, area);
    view.state.scroll_down(7);
    view.content.y = 20;
    view.visible.y = 10;
    draw(&mut view, &mut terminal, area);
    assert_eq!(view.state.scroll_offset().y, 7);
    assert_eq!(view.state.max_scroll_offset().y, 10);
}

#[test]
fn render_starts_a_deadline_when_measured_content_stops_fitting() {
    let area = Rect::new(0, 0, 12, 4);
    let mut terminal = Terminal::new(TestBackend::new(12, 4)).unwrap();
    for (content, visible) in [(8, 7), (9, 8)] {
        let mut view = MeasuredView {
            state: ScrollViewState::new(ScrollWhen::ForLargeContent, Some(Duration::from_secs(60))),
            content: PointUsize::new(8, 1),
            visible: PointUsize::new(7, 1),
        };
        for width in [7, 8, 0, 7, 8] {
            view.visible.x = width;
            assert_eq!(draw(&mut view, &mut terminal, area), None);
            assert_eq!(view.state.scroll_bar_hide_time(), None);
        }
        view.content.x = content;
        view.visible.x = visible;
        let deadline = draw(&mut view, &mut terminal, area).unwrap();
        assert_eq!(draw(&mut view, &mut terminal, area), Some(deadline));
    }
}

#[test]
fn cell_based_view_handles_empty_and_one_cell_tracks() {
    let mut terminal = Terminal::new(TestBackend::new(4, 4)).unwrap();
    let mut view = View(ScrollViewState::new(ScrollWhen::ForLargeContent, None));
    let cell = Rect::new(2, 1, 1, 1);
    view.0.set_latest_content_size(PointUsize::new(1, 1));
    draw(&mut view, &mut terminal, cell);
    assert_only_thumb(&terminal, Rect::default(), THICK_VERTICAL);

    view.0.set_latest_content_size(PointUsize::new(1, 2));
    for empty in [Rect::new(2, 1, 0, 1), Rect::new(2, 1, 1, 0)] {
        draw(&mut view, &mut terminal, empty);
        assert_only_thumb(&terminal, Rect::default(), THICK_VERTICAL);
    }
    draw(&mut view, &mut terminal, cell);
    assert_eq!(view.0.latest_scroll_sizes().viewport, PointUsize::new(1, 1));
    assert_eq!(view.0.max_scroll_offset(), PointUsize::new(0, 1));
    assert_only_thumb(&terminal, cell, THICK_VERTICAL);
}

#[test]
fn always_scroll_uses_the_last_item_as_its_maximum_offset() {
    let mut terminal = Terminal::new(TestBackend::new(4, 10)).unwrap();
    let mut view = MeasuredView {
        state: ScrollViewState::new(ScrollWhen::Always, None),
        content: PointUsize::new(1, 5),
        visible: PointUsize::new(1, 2),
    };
    let area = Rect::new(1, 0, 2, 10);
    draw(&mut view, &mut terminal, area);
    view.state.scroll_down(2);
    draw(&mut view, &mut terminal, area);
    assert_eq!(view.state.max_scroll_offset().y, 4);
    assert_only_thumb(&terminal, Rect::new(2, 3, 1, 4), THICK_VERTICAL);
}

#[test]
fn thumb_scales_large_unit_counts_with_the_always_scroll_policy() {
    let mut terminal = Terminal::new(TestBackend::new(4, 10)).unwrap();
    let mut view = MeasuredView {
        state: ScrollViewState::new(ScrollWhen::Always, None),
        content: PointUsize::new(1, usize::MAX),
        visible: PointUsize::new(1, usize::MAX / 2),
    };
    let area = Rect::new(1, 1, 2, 8);
    draw(&mut view, &mut terminal, area);
    view.state.scroll_down(usize::MAX / 2);
    draw(&mut view, &mut terminal, area);
    assert_only_thumb(&terminal, Rect::new(2, 3, 1, 3), THICK_VERTICAL);
}
