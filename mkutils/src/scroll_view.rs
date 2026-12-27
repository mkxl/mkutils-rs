use crate::{
    geometry::Axis,
    scroll_view_state::{ScrollSizeSet, ScrollViewState},
    utils::Utils,
};
use num::Zero;
use ratatui::{Frame, layout::Rect, style::Style};
use std::time::Instant;

pub trait ScrollView {
    fn scroll_view_state(&self) -> &ScrollViewState;

    fn scroll_view_state_mut(&mut self) -> &mut ScrollViewState;

    fn render_content(&self, frame: &mut Frame, render_content_area: Rect);

    fn render_misc(&self, _frame: &mut Frame, _render_scroll_view_area: Rect) {}

    fn get_scroll_bar_style(&self) -> Style {
        Style::default()
    }

    fn render_scroll_bars(&self, frame: &mut Frame, render_content_area: Rect) -> Option<Instant> {
        // NOTE: these can each be computed after separate early returns below, but we still
        // capture and group them here for readability
        let scroll_view_state = self.scroll_view_state();
        let max_scroll_offset = scroll_view_state.max_scroll_offset();
        let scroll_bar_style = self.get_scroll_bar_style();

        if render_content_area.is_empty()
            || !scroll_view_state.should_render_scroll_bars()
            || max_scroll_offset.is_zero()
        {
            return None;
        }

        if max_scroll_offset.x.is_positive() {
            scroll_view_state.scroll_bar(scroll_bar_style).render(
                Axis::Horizontal,
                render_content_area,
                frame.buffer_mut(),
            );
        }

        if max_scroll_offset.y.is_positive() {
            scroll_view_state.scroll_bar(scroll_bar_style).render(
                Axis::Vertical,
                render_content_area,
                frame.buffer_mut(),
            );
        }

        scroll_view_state.scroll_bar_hide_time()
    }

    fn get_render_content_area(&self, render_scroll_view_area: Rect) -> Rect {
        render_scroll_view_area
    }

    fn get_latest_scroll_sizes(&self, render_scroll_view_area: Rect) -> ScrollSizeSet {
        self.scroll_view_state()
            .latest_scroll_sizes()
            .with_viewport(render_scroll_view_area.as_size().into())
    }

    fn render(&mut self, frame: &mut Frame, render_scroll_view_area: Rect) -> Option<Instant> {
        let render_content_area = self.get_render_content_area(render_scroll_view_area);
        let latest_scroll_sizes = self.get_latest_scroll_sizes(render_scroll_view_area);

        self.scroll_view_state_mut()
            .set_latest_scroll_sizes(latest_scroll_sizes);
        self.render_content(frame, render_content_area);

        let scroll_bar_hide_time = self.render_scroll_bars(frame, render_content_area);

        self.render_misc(frame, render_scroll_view_area);

        scroll_bar_hide_time
    }
}
