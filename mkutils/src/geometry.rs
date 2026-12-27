use crate::{saturating_add_signed::SaturatingAddSigned, utils::Utils};
use derive_more::{Add, Constructor, IsVariant, Sub};
use mkutils_macros::{
    SaturatingAdd as SaturatingAddImpl, SaturatingAddSigned as SaturatingAddSignedImpl,
    SaturatingSub as SaturatingSubImpl, Toggle,
};
use num::traits::{ConstZero, SaturatingSub, Zero};
use ratatui::layout::{Direction, Position, Size};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, IsVariant, Toggle)]
pub enum Axis {
    Horizontal,
    Vertical,
}

impl Axis {
    #[must_use]
    pub const fn direction(&self) -> Direction {
        match self {
            Self::Horizontal => Direction::Horizontal,
            Self::Vertical => Direction::Vertical,
        }
    }
}

impl From<Axis> for Direction {
    fn from(axis: Axis) -> Self {
        axis.direction()
    }
}

// NOTE-ee355f
#[derive(
    Add,
    Clone,
    Constructor,
    Copy,
    Debug,
    Default,
    Deserialize,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd,
    SaturatingAddImpl,
    SaturatingSubImpl,
    SaturatingAddSignedImpl,
    Serialize,
    Sub,
)]
#[saturating_add_signed(assoc(type Signed = Point<<T as SaturatingAddSigned>::Signed>))]
pub struct Point<T> {
    pub x: T,
    pub y: T,
}

impl<T> Point<T> {
    // TODO: would like to have an [impl<T, S: Into<T>> From<Point<S>> for Point<T>]
    // impl but conflicts with [From<T> for T] when [S = T] in the first
    pub fn into_point<S: From<T>>(self) -> Point<S> {
        self.x.pair(self.y).into()
    }

    pub fn into_pair(self) -> (T, T) {
        self.into()
    }

    pub const fn get(&self, axis: Axis) -> &T {
        match axis {
            Axis::Horizontal => &self.x,
            Axis::Vertical => &self.y,
        }
    }

    pub const fn get_mut(&mut self, axis: Axis) -> &mut T {
        match axis {
            Axis::Horizontal => &mut self.x,
            Axis::Vertical => &mut self.y,
        }
    }

    pub fn take(self, axis: Axis) -> T {
        match axis {
            Axis::Horizontal => self.x,
            Axis::Vertical => self.y,
        }
    }
}

impl<T: Ord> Point<T> {
    #[must_use]
    pub fn componentwise_min(self, other: Self) -> Self {
        let x = self.x.min(other.x);
        let y = self.y.min(other.y);

        Self::new(x, y)
    }

    #[must_use]
    pub fn componentwise_max(self, other: Self) -> Self {
        let x = self.x.max(other.x);
        let y = self.y.max(other.y);

        Self::new(x, y)
    }
}

impl<T: Clone> Point<T> {
    pub fn from_scalar(scalar: T) -> Self {
        Self::new(scalar.clone(), scalar)
    }
}

impl<T: ConstZero> Point<T> {
    pub const ZERO: Self = Self { x: T::ZERO, y: T::ZERO };
}

impl<T: Zero> Point<T> {
    pub fn is_empty(&self) -> bool {
        self.x.is_zero() || self.y.is_zero()
    }
}

impl<T: Zero> Zero for Point<T> {
    fn zero() -> Self {
        Self::new(T::zero(), T::zero())
    }

    fn is_zero(&self) -> bool {
        self.x.is_zero() && self.y.is_zero()
    }
}

impl<T: SaturatingSub> Point<T> {
    #[must_use]
    pub fn saturating_sub_scalar(&self, rhs: &T) -> Self {
        let x = self.x.saturating_sub(rhs);
        let y = self.y.saturating_sub(rhs);

        Self::new(x, y)
    }
}

impl<T, X: Into<T>, Y: Into<T>> From<(X, Y)> for Point<T> {
    fn from((x, y): (X, Y)) -> Self {
        Self::new(x.into(), y.into())
    }
}

impl<T: From<u16>> From<Position> for Point<T> {
    fn from(position: Position) -> Self {
        position.convert::<(u16, u16)>().into()
    }
}

impl<T: Into<u16>> From<Point<T>> for Position {
    fn from(point: Point<T>) -> Self {
        Self::new(point.x.into(), point.y.into())
    }
}

impl<T: From<u16>> From<Size> for Point<T> {
    fn from(size: Size) -> Self {
        size.convert::<(u16, u16)>().into()
    }
}

impl<T: Into<u16>> From<Point<T>> for Size {
    fn from(point: Point<T>) -> Self {
        Self::new(point.x.into(), point.y.into())
    }
}

impl<T, X: From<T>, Y: From<T>> From<Point<T>> for (X, Y) {
    fn from(point: Point<T>) -> Self {
        point.x.convert::<X>().pair(point.y.into())
    }
}

pub type PointI16 = Point<i16>;
pub type PointIsize = Point<isize>;
pub type PointU16 = Point<u16>;
pub type PointUsize = Point<usize>;
