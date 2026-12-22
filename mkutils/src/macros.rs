#[macro_export]
macro_rules! when {
    ($($tokens:tt)*) => {{
        if $($tokens)* { true } else { false }
    }};
}

#[cfg(feature = "async")]
#[macro_export]
macro_rules! loop_select {
    ( $($tt:tt)* ) => {
        loop {
            ::tokio::select! { $($tt)* }
        }
    }
}

#[macro_export]
macro_rules! foldr {
    ($combine:path; $value:expr $(,)?) => {
        $value
    };
    ($combine:path; $head:expr, $($tail:expr),+ $(,)?) => {
        $combine($head, $crate::foldr!($combine; $($tail),+))
    };
}

#[macro_export]
macro_rules! max {
    ($($args:tt)+) => {
        $crate::foldr!(::std::cmp::max; $($args)+)
    };
}

#[macro_export]
macro_rules! min {
    ($($args:tt)+) => {
        $crate::foldr!(::std::cmp::min; $($args)+)
    };
}

#[macro_export]
macro_rules! map {
    ($(type $ty:ty;)? $($key:expr => $value:expr),* $(,)?) => {{
        #[allow(unused_mut)]
        let mut collection $(: $ty)? = ::std::default::Default::default();

        $(
            ::std::iter::Extend::extend(
                &mut collection,
                ::std::iter::once(($key.into(), $value.into())),
            );
        )*

        collection
    }};
}
