use crate::{geometry::Orientation, scroll_view_state::ScrollViewState, utils::Utils};
use num::Zero;
use ratatui::{Frame, layout::Rect, style::Style};
use std::time::Instant;

pub trait ScrollView {
    fn scroll_view_state(&self) -> &ScrollViewState;

    fn scroll_view_state_mut(&mut self) -> &mut ScrollViewState;

    fn render_content(&self, frame: &mut Frame, content_area: Rect);

    fn render_misc(&self, _frame: &mut Frame, _scroll_view_area: Rect) {}

    fn scroll_bar_style(&self) -> Style {
        Style::default()
    }

    fn render_scroll_bars(&self, frame: &mut Frame, content_area: Rect) -> Option<Instant> {
        // NOTE: these can each be computed after separate early returns below, but we still
        // capture and group them here for readability
        let scroll_view_state = self.scroll_view_state();
        let max_scroll_offset = scroll_view_state.max_scroll_offset();
        let scroll_bar_style = self.scroll_bar_style();

        if content_area.is_empty() || !scroll_view_state.should_render_scroll_bars() || max_scroll_offset.is_zero() {
            return None;
        }

        if max_scroll_offset.x.is_positive() {
            scroll_view_state
                .scroll_bar(Orientation::Horizontal, scroll_bar_style)
                .render(content_area, frame.buffer_mut());
        }

        if max_scroll_offset.y.is_positive() {
            scroll_view_state
                .scroll_bar(Orientation::Vertical, scroll_bar_style)
                .render(content_area, frame.buffer_mut());
        }

        scroll_view_state.scroll_bar_hide_time()
    }

    fn content_area(&self, scroll_view_area: Rect) -> Rect {
        scroll_view_area
    }

    fn render(&mut self, frame: &mut Frame, scroll_view_area: Rect) -> Option<Instant> {
        let content_area = self.content_area(scroll_view_area);
        let scroll_view_state = self.scroll_view_state_mut();

        scroll_view_state.set_latest_scroll_view_area_size(scroll_view_area.as_size().into());
        self.render_content(frame, content_area);

        let scroll_bar_hide_time = self.render_scroll_bars(frame, content_area);

        self.render_misc(frame, scroll_view_area);

        scroll_bar_hide_time
    }
}
