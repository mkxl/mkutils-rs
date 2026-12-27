use crate::{
    geometry::{Axis, Point, PointUsize},
    scroll_bar::ScrollBar,
    utils::Utils,
};
use crossterm::event::MouseEventKind;
use derive_more::{Constructor, From};
use derive_setters::Setters;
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

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Direction {
    Left,
    Right,
    Up,
    Down,
}

impl Direction {
    #[must_use]
    pub fn from_mouse_event_kind(mouse_event_kind: MouseEventKind) -> Option<Self> {
        match mouse_event_kind {
            MouseEventKind::ScrollLeft => Self::Left.some(),
            MouseEventKind::ScrollRight => Self::Right.some(),
            MouseEventKind::ScrollUp => Self::Up.some(),
            MouseEventKind::ScrollDown => Self::Down.some(),
            _ => None,
        }
    }

    #[must_use]
    pub const fn axis(&self) -> Axis {
        match self {
            Self::Left | Self::Right => Axis::Horizontal,
            Self::Up | Self::Down => Axis::Vertical,
        }
    }
}

#[derive(Clone, Constructor, Copy, Setters)]
#[setters(prefix = "with_")]
pub struct ScrollSizeSet {
    pub content: PointUsize,
    pub viewport: PointUsize,
}

impl ScrollSizeSet {
    pub const ZERO: Self = Self::new(PointUsize::ZERO, PointUsize::ZERO);

    #[must_use]
    pub fn viewport_is_empty(&self) -> bool {
        self.viewport.is_empty()
    }

    #[must_use]
    pub const fn content_horizontally_fits_in_viewport(&self) -> bool {
        self.content.x <= self.viewport.x
    }
}

pub struct ScrollViewState {
    scroll_offset: PointUsize,
    scroll_when: ScrollWhen,
    latest_scroll_sizes: ScrollSizeSet,
    latest_scroll_time: Option<Instant>,
    render_scroll_bars_timeout: Option<Duration>,
}

impl ScrollViewState {
    const INITIAL_SCROLL_OFFSET: PointUsize = PointUsize::ZERO;
    const INITIAL_LATEST_SCROLL_SIZES: ScrollSizeSet = ScrollSizeSet::ZERO;

    #[must_use]
    pub const fn new(scroll_when: ScrollWhen, render_scroll_bars_timeout: Option<Duration>) -> Self {
        let scroll_offset = Self::INITIAL_SCROLL_OFFSET;
        let latest_scroll_sizes = Self::INITIAL_LATEST_SCROLL_SIZES;
        let latest_scroll_time = None;

        Self {
            scroll_offset,
            scroll_when,
            latest_scroll_sizes,
            latest_scroll_time,
            render_scroll_bars_timeout,
        }
    }

    fn scroll_count(&self, scroll_count_type: ScrollCountType, axis: Axis) -> usize {
        match scroll_count_type {
            ScrollCountType::Fixed(scroll_count) => scroll_count,
            ScrollCountType::PageSize => self.latest_scroll_sizes.viewport.get(axis).copied(),
        }
    }

    #[must_use]
    pub fn max_scroll_offset(&self) -> PointUsize {
        match self.scroll_when {
            ScrollWhen::Always => self.latest_scroll_sizes.content.saturating_sub_scalar(&usize::ONE),
            ScrollWhen::ForLargeContent => self
                .latest_scroll_sizes
                .content
                .saturating_sub(&self.latest_scroll_sizes.viewport),
        }
    }

    #[must_use]
    pub const fn scroll_offset(&self) -> PointUsize {
        self.scroll_offset
    }

    #[must_use]
    pub const fn latest_scroll_sizes(&self) -> ScrollSizeSet {
        self.latest_scroll_sizes
    }

    pub fn reset_latest_scroll_time(&mut self) {
        self.latest_scroll_time = Instant::now().some();
    }

    pub fn set_latest_scroll_sizes(&mut self, latest_scroll_sizes: ScrollSizeSet) {
        let content_previously_horizontally_fit_in_viewport = !self.latest_scroll_sizes.viewport_is_empty()
            && self.latest_scroll_sizes.content_horizontally_fits_in_viewport();
        let content_currently_horizontally_overflows_viewport =
            !latest_scroll_sizes.viewport_is_empty() && !latest_scroll_sizes.content_horizontally_fits_in_viewport();

        self.latest_scroll_sizes = latest_scroll_sizes;
        self.scroll_offset = self.scroll_offset.componentwise_min(self.max_scroll_offset());

        if content_previously_horizontally_fit_in_viewport && content_currently_horizontally_overflows_viewport {
            self.reset_latest_scroll_time();
        }
    }

    pub fn set_latest_content_size(&mut self, latest_content_size: PointUsize) {
        let latest_scroll_sizes = self.latest_scroll_sizes.with_content(latest_content_size);

        self.set_latest_scroll_sizes(latest_scroll_sizes);
    }

    pub fn set_latest_viewport_size(&mut self, latest_viewport_size: PointUsize) {
        let latest_scroll_sizes = self.latest_scroll_sizes.with_viewport(latest_viewport_size);

        self.set_latest_scroll_sizes(latest_scroll_sizes);
    }

    fn scroll_impl(&mut self, scroll_count_type: ScrollCountType, axis: Axis, add: bool) {
        let scroll_count = self.scroll_count(scroll_count_type, axis);
        let max_scroll_offset = self.max_scroll_offset().get(axis).copied();

        self.reset_latest_scroll_time();

        let scroll_offset = self.scroll_offset.get_mut(axis);

        scroll_offset
            .saturating_add_or_sub(&scroll_count, add)
            .min(max_scroll_offset)
            .assign_to(scroll_offset);
    }

    pub fn scroll_down(&mut self, scroll_count_type: impl Into<ScrollCountType>) {
        self.scroll_impl(scroll_count_type.into(), Axis::Vertical, true);
    }

    pub fn scroll_up(&mut self, scroll_count_type: impl Into<ScrollCountType>) {
        self.scroll_impl(scroll_count_type.into(), Axis::Vertical, false);
    }

    pub fn scroll_left(&mut self, scroll_count_type: impl Into<ScrollCountType>) {
        self.scroll_impl(scroll_count_type.into(), Axis::Horizontal, false);
    }

    pub fn scroll_right(&mut self, scroll_count_type: impl Into<ScrollCountType>) {
        self.scroll_impl(scroll_count_type.into(), Axis::Horizontal, true);
    }

    pub fn scroll(&mut self, direction: Direction, scroll_count_type: impl Into<ScrollCountType>) {
        match direction {
            Direction::Left => self.scroll_left(scroll_count_type),
            Direction::Right => self.scroll_right(scroll_count_type),
            Direction::Up => self.scroll_up(scroll_count_type),
            Direction::Down => self.scroll_down(scroll_count_type),
        }
    }

    pub fn scroll_along_axis(&mut self, direction: Direction, scroll_vector: Point<impl Into<ScrollCountType>>) {
        let scroll_count_type = scroll_vector.take(direction.axis());

        self.scroll(direction, scroll_count_type);
    }

    #[must_use]
    pub const fn scroll_bar(&self, style: Style) -> ScrollBar<'_> {
        ScrollBar::new(self, style)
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
