use crate::utils::Utils;
use serde::{
    Deserialize, Deserializer,
    de::{DeserializeSeed, Error, SeqAccess, Visitor},
};
use std::{
    fmt::{Display, Error as FmtError, Formatter},
    marker::PhantomData,
};

// NOTE: the [Visitor] impls below are disambiguated by their phantom tuple arities; add a marker type parameter
// (e.g. [TryMapVisitor<M, T, F>]) if a future visitor shares the same tuple arity
pub struct TryMapVisitor<T, F> {
    func: F,
    phantom: PhantomData<T>,
}

impl<T, F> TryMapVisitor<T, F> {
    pub const fn new(func: F) -> Self {
        let phantom = PhantomData;

        Self { func, phantom }
    }
}

pub type TryMapSeqVisitor<X, Y, C, E, F> = TryMapVisitor<(X, Y, C, E), F>;
pub type TryMapStrVisitor<T, E, F> = TryMapVisitor<(T, E), F>;
pub type TryMapStrSeqVisitor<T, C, E, F> = TryMapVisitor<(T, C, E), F>;

impl<'de, X: Deserialize<'de>, Y, C: Default + Extend<Y>, E: Display, F: FnMut(X) -> Result<Y, E>> Visitor<'de>
    for TryMapSeqVisitor<X, Y, C, E, F>
{
    type Value = C;

    fn expecting(&self, formatter: &mut Formatter) -> Result<(), FmtError> {
        std::write!(formatter, "a sequence of {element_type}", element_type = Y::type_name())
    }

    fn visit_seq<A: SeqAccess<'de>>(mut self, mut seq: A) -> Result<Self::Value, A::Error> {
        let mut collection = C::default();

        while let Some(item) = seq.next_element::<X>()? {
            (self.func)(item)
                .map_err(A::Error::custom)?
                .push_to(collection.ref_mut());
        }

        collection.ok()
    }
}

// NOTE: using a custom [Visitor] with [Visitor::visit_str] accepts both borrowed and owned strings without allocating;
// [<&str>::deserialize] rejects owned/escaped strings, and [Cow::deserialize] always allocates a [String]
impl<T, E: Display, F: FnOnce(&str) -> Result<T, E>> Visitor<'_> for TryMapStrVisitor<T, E, F> {
    type Value = T;

    fn expecting(&self, formatter: &mut Formatter) -> Result<(), FmtError> {
        std::write!(
            formatter,
            "a string representing {value_type}",
            value_type = T::type_name()
        )
    }

    fn visit_str<E2: Error>(self, value: &str) -> Result<Self::Value, E2> {
        (self.func)(value).map_err(E2::custom)
    }
}

impl<'de, T, E: Display, F: FnMut(&str) -> Result<T, E>> DeserializeSeed<'de> for &mut TryMapStrVisitor<T, E, F> {
    type Value = T;

    fn deserialize<D: Deserializer<'de>>(self, deserializer: D) -> Result<Self::Value, D::Error> {
        let str_visitor = TryMapStrVisitor::new(self.func.ref_mut());

        deserializer.deserialize_str(str_visitor)
    }
}

impl<'de, T, C: Default + Extend<T>, E: Display, F: FnMut(&str) -> Result<T, E>> Visitor<'de>
    for TryMapStrSeqVisitor<T, C, E, F>
{
    type Value = C;

    fn expecting(&self, formatter: &mut Formatter) -> Result<(), FmtError> {
        std::write!(formatter, "a sequence of {element_type}", element_type = T::type_name())
    }

    fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<Self::Value, A::Error> {
        let mut collection = C::default();
        let mut str_visitor = TryMapStrVisitor::new(self.func);

        while let Some(item) = seq.next_element_seed(str_visitor.ref_mut())? {
            collection.push_item(item);
        }

        collection.ok()
    }
}
