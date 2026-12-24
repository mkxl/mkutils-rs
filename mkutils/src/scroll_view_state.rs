use crate::{
    geometry::{Orientation, Point, PointUsize},
    scroll_bar::ScrollBar,
    utils::Utils,
};
use crossterm::event::MouseEventKind;
use derive_more::From;
use mkutils_macros::Toggle;
use num::traits::{ConstOne, SaturatingSub};
use ratatui::style::Style;
use std::time::{Duration, Instant};

#[derive(Clone, Copy, Toggle)]
pub enum ScrollWhen {
    Always,
    ForLargeContent,
}

#[derive(Clone, Copy, From)]
pub enum ScrollCountType {
    Fixed(usize),
    PageSize,
}

pub struct ScrollViewState {
    scroll_offset: PointUsize,
    scroll_when: ScrollWhen,
    latest_content_size: PointUsize,
    latest_scroll_view_area_size: PointUsize,
    latest_scroll_time: Option<Instant>,
    render_scroll_bars_timeout: Option<Duration>,
}

impl ScrollViewState {
    const INITIAL_SCROLL_OFFSET: PointUsize = PointUsize::ZERO;
    const INITIAL_LATEST_CONTENT_SIZE: PointUsize = PointUsize::ZERO;
    const INITIAL_LATEST_SCROLL_VIEW_AREA_SIZE: PointUsize = PointUsize::ZERO;

    #[must_use]
    pub const fn new(scroll_when: ScrollWhen, render_scroll_bars_timeout: Option<Duration>) -> Self {
        let scroll_offset = Self::INITIAL_SCROLL_OFFSET;
        let latest_content_size = Self::INITIAL_LATEST_CONTENT_SIZE;
        let latest_scroll_view_area_size = Self::INITIAL_LATEST_SCROLL_VIEW_AREA_SIZE;
        let latest_scroll_time = None;

        Self {
            scroll_offset,
            scroll_when,
            latest_content_size,
            latest_scroll_view_area_size,
            latest_scroll_time,
            render_scroll_bars_timeout,
        }
    }

    fn scroll_count(&self, scroll_count_type: ScrollCountType, orientation: Orientation) -> usize {
        match scroll_count_type {
            ScrollCountType::Fixed(scroll_count) => scroll_count,
            ScrollCountType::PageSize => self.latest_scroll_view_area_size.get(orientation).copied(),
        }
    }

    #[must_use]
    pub fn max_scroll_offset(&self) -> PointUsize {
        match self.scroll_when {
            ScrollWhen::Always => self.latest_content_size.saturating_sub_scalar(&usize::ONE),
            ScrollWhen::ForLargeContent => self
                .latest_content_size
                .saturating_sub(&self.latest_scroll_view_area_size),
        }
    }

    #[must_use]
    pub const fn scroll_offset(&self) -> PointUsize {
        self.scroll_offset
    }

    #[must_use]
    pub const fn latest_content_size(&self) -> PointUsize {
        self.latest_content_size
    }

    #[must_use]
    pub const fn latest_scroll_view_area_size(&self) -> PointUsize {
        self.latest_scroll_view_area_size
    }

    pub fn set_latest_sizes(&mut self, latest_content_size: PointUsize, latest_scroll_view_area_size: PointUsize) {
        self.latest_content_size = latest_content_size;
        self.latest_scroll_view_area_size = latest_scroll_view_area_size;
        self.scroll_offset = self.scroll_offset.componentwise_min(self.max_scroll_offset());
    }

    pub fn set_latest_content_size(&mut self, latest_content_size: PointUsize) {
        self.set_latest_sizes(latest_content_size, self.latest_scroll_view_area_size);
    }

    pub fn set_latest_scroll_view_area_size(&mut self, latest_scroll_view_area_size: PointUsize) {
        self.set_latest_sizes(self.latest_content_size, latest_scroll_view_area_size);
    }

    pub fn reset_latest_scroll_time(&mut self) {
        self.latest_scroll_time = Instant::now().some();
    }

    fn scroll(&mut self, scroll_count_type: ScrollCountType, orientation: Orientation, add: bool) {
        let scroll_count = self.scroll_count(scroll_count_type, orientation);
        let max_scroll_offset = self.max_scroll_offset().get(orientation).copied();

        self.reset_latest_scroll_time();

        let scroll_offset = self.scroll_offset.get_mut(orientation);

        scroll_offset
            .saturating_add_or_sub(&scroll_count, add)
            .min(max_scroll_offset)
            .assign_to(scroll_offset);
    }

    pub fn scroll_down(&mut self, scroll_count_type: impl Into<ScrollCountType>) {
        self.scroll(scroll_count_type.into(), Orientation::Vertical, true);
    }

    pub fn scroll_up(&mut self, scroll_count_type: impl Into<ScrollCountType>) {
        self.scroll(scroll_count_type.into(), Orientation::Vertical, false);
    }

    pub fn scroll_left(&mut self, scroll_count_type: impl Into<ScrollCountType>) {
        self.scroll(scroll_count_type.into(), Orientation::Horizontal, false);
    }

    pub fn scroll_right(&mut self, scroll_count_type: impl Into<ScrollCountType>) {
        self.scroll(scroll_count_type.into(), Orientation::Horizontal, true);
    }

    pub fn on_scroll(
        &mut self,
        mouse_event_kind: MouseEventKind,
        scroll_count_type: Point<impl Into<ScrollCountType>>,
    ) {
        match mouse_event_kind {
            MouseEventKind::ScrollLeft => self.scroll_left(scroll_count_type.x),
            MouseEventKind::ScrollRight => self.scroll_right(scroll_count_type.x),
            MouseEventKind::ScrollUp => self.scroll_up(scroll_count_type.y),
            MouseEventKind::ScrollDown => self.scroll_down(scroll_count_type.y),
            _ignored_mouse_event_kind => {}
        }
    }

    #[must_use]
    pub fn scroll_bar(&self, orientation: Orientation, style: Style) -> ScrollBar {
        ScrollBar::new(
            self.scroll_offset(),
            self.max_scroll_offset(),
            self.latest_content_size(),
            orientation,
            style,
        )
    }

    #[must_use]
    pub fn scroll_bar_hide_time(&self) -> Option<Instant> {
        self.latest_scroll_time?.checked_add(self.render_scroll_bars_timeout?)
    }

    #[must_use]
    pub fn should_render_scroll_bars(&self) -> bool {
        // NOTE:
        // - if there's a hide time, render the scroll bar only if the hide time has not yet occurred
        // - if there's no hide time, render the scroll bar only if there's no timeout or the user has already scrolled
        match self.scroll_bar_hide_time() {
            Some(scroll_bar_hide_time) => !scroll_bar_hide_time.has_happened(),
            None => self.render_scroll_bars_timeout.is_none() || self.latest_scroll_time.is_some(),
        }
    }
}
