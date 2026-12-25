use crate::{
    geometry::{Axis, Point},
    scroll_view_state::ScrollViewState,
    utils::Utils,
};
use derive_more::Constructor;
use num::Zero;
use ratatui::{
    buffer::Buffer,
    layout::Rect,
    style::Style,
    symbols::line::{THICK_HORIZONTAL, THICK_VERTICAL},
};

#[derive(Constructor)]
pub struct ScrollBar<'a> {
    state: &'a ScrollViewState,
    axis: Axis,
    style: Style,
}

impl ScrollBar<'_> {
    const VERTICAL_THUMB_AREA_WIDTH: u16 = 1;
    const VERTICAL_THUMB_AREA_MIN_HEIGHT: u16 = 1;
    const SYMBOLS: Point<&'static str> = Point::new(THICK_HORIZONTAL, THICK_VERTICAL);

    fn vertical_thumb_area(&self, render_content_area: Rect) -> Rect {
        let content_units = self.state.latest_content_size().take(self.axis);
        let max_scroll_offset = self.state.max_scroll_offset().take(self.axis);
        if render_content_area.is_empty() || content_units.is_zero() || max_scroll_offset.is_zero() {
            return Rect::default();
        }

        let visible_scroll_units = self.state.latest_scroll_view_area_size().take(self.axis);
        let thumb_area_height = visible_scroll_units
            .interpolate(0, content_units, 0, render_content_area.height)
            .cast_or_max::<u16>()
            .max(Self::VERTICAL_THUMB_AREA_MIN_HEIGHT);
        let max_thumb_offset_cells = render_content_area.height - thumb_area_height;
        let scroll_offset = self.state.scroll_offset().take(self.axis);
        let thumb_offset_cells = scroll_offset.interpolate(0, max_scroll_offset, 0, max_thumb_offset_cells);
        let thumb_area_y = render_content_area.y.saturating_add(thumb_offset_cells.cast_or_max());
        let thumb_area_x = render_content_area
            .right()
            .saturating_sub(Self::VERTICAL_THUMB_AREA_WIDTH);

        Rect::new(
            thumb_area_x,
            thumb_area_y,
            Self::VERTICAL_THUMB_AREA_WIDTH,
            thumb_area_height,
        )
    }

    fn thumb_area(&self, render_content_area: Rect) -> Rect {
        match self.axis {
            Axis::Horizontal => self.vertical_thumb_area(render_content_area.transpose()).transpose(),
            Axis::Vertical => self.vertical_thumb_area(render_content_area),
        }
    }

    // NOTE: we intentionally don't implement [Widget] for [ScrollBar] using this
    // [render()] method as the supplied [Rect] argument should be for the area
    // of the content this is a scroll bar for and not for the area of the scroll
    // bar itself
    pub fn render(&self, render_content_area: Rect, buffer: &mut Buffer) {
        let symbol = Self::SYMBOLS.get(self.axis);

        for position in self.thumb_area(render_content_area).positions() {
            if let Some(cell) = buffer.cell_mut(position) {
                cell.set_symbol(symbol);
                cell.set_style(self.style);
            }
        }
    }
}
