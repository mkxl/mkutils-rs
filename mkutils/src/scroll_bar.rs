use crate::{
    geometry::{Axis, Point, PointU16},
    scroll_view_state::ScrollViewState,
    utils::Utils,
};
use derive_more::Constructor;
use num::{
    Zero,
    traits::{ConstOne, SaturatingAdd},
};
use ratatui::{
    buffer::Buffer,
    layout::Rect,
    style::Style,
    symbols::line::{THICK_HORIZONTAL, THICK_VERTICAL},
};

#[derive(Constructor)]
pub struct ScrollBar<'a> {
    scroll_view_state: &'a ScrollViewState,
    style: Style,
}

impl ScrollBar<'_> {
    const THUMB_AREA_WIDTH: u16 = u16::ONE;
    const THUMB_AREA_MIN_HEIGHT: u16 = u16::ONE;
    const SYMBOLS: Point<&'static str> = Point::new(THICK_HORIZONTAL, THICK_VERTICAL);

    fn thumb_area(&self, axis: Axis, render_content_area: Rect) -> Rect {
        let latest_scroll_sizes = self.scroll_view_state.latest_scroll_sizes();
        let content_height = latest_scroll_sizes.content.take(axis);
        let max_scroll_offset_y = self.scroll_view_state.max_scroll_offset().take(axis);

        if render_content_area.is_empty() || content_height.is_zero() || max_scroll_offset_y.is_zero() {
            return Rect::default();
        }

        let viewport_height = latest_scroll_sizes.viewport.take(axis);
        let thumb_track_height = render_content_area.as_size().convert::<PointU16>().take(axis);
        let thumb_area_height = viewport_height
            .interpolate(content_height, thumb_track_height)
            .max(Self::THUMB_AREA_MIN_HEIGHT);
        let max_thumb_offset_y = thumb_track_height.saturating_sub(thumb_area_height);
        let scroll_offset_y = self.scroll_view_state.scroll_offset().take(axis);
        let thumb_offset_y = scroll_offset_y.interpolate(max_scroll_offset_y, max_thumb_offset_y);
        let render_content_area_pos = render_content_area.as_position().convert::<PointU16>();
        let render_content_area_size = render_content_area.as_size().convert::<PointU16>();
        let thumb_area_y = render_content_area_pos.take(axis).saturating_add(thumb_offset_y);

        // NOTE: this is basically [<rect>.right().saturating_sub(Self::THUMB_AREA_WIDTH)]
        let thumb_area_x = render_content_area_pos
            .saturating_add(&render_content_area_size)
            .take(axis.transpose())
            .saturating_sub(Self::THUMB_AREA_WIDTH);

        if axis.is_vertical() {
            Rect::new(thumb_area_x, thumb_area_y, Self::THUMB_AREA_WIDTH, thumb_area_height)
        } else {
            Rect::new(thumb_area_y, thumb_area_x, thumb_area_height, Self::THUMB_AREA_WIDTH)
        }
    }

    // NOTE: we intentionally don't implement [Widget] for [ScrollBar] using this
    // [render()] method as the supplied [Rect] argument should be for the area
    // of the content this is a scroll bar for and not for the area of the scroll
    // bar itself
    pub fn render(&self, axis: Axis, render_content_area: Rect, buffer: &mut Buffer) {
        let symbol = Self::SYMBOLS.get(axis);

        for position in self.thumb_area(axis, render_content_area).positions() {
            if let Some(cell) = buffer.cell_mut(position) {
                cell.set_symbol(symbol);
                cell.set_style(self.style);
            }
        }
    }
}
