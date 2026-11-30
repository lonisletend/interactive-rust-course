//! 第 21 课参考实现：声明宏（`macro_rules!`）、卫生性、编译期计数与样板消除

#[macro_export]
macro_rules! str_map {
    ( $( $k:expr => $v:expr ),* $(,)? ) => {{
        let cap = $crate::count_args!($($k),*);
        let mut map = ::std::collections::HashMap::<String, String>::with_capacity(cap);
        $(
            map.insert(::core::convert::Into::into($k), ::core::convert::Into::into($v));
        )*
        map
    }};
}

#[macro_export]
macro_rules! count_args {
    (@unit $_:expr) => { () };
    ( $( $item:expr ),* $(,)? ) => {
        <[()]>::len(&[ $( $crate::count_args!(@unit $item) ),* ])
    };
}

#[macro_export]
macro_rules! pipe {
    ($val:expr $(,)?) => {
        $val
    };
    ($val:expr => $func:expr $(=> $rest:expr)* $(,)?) => {{
        let func = $func;
        let next = func($val);
        $crate::pipe!(next $(=> $rest)*)
    }};
}

#[macro_export]
macro_rules! define_id_type {
    ($vis:vis $name:ident ($inner:ty)) => {
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
        $vis struct $name(pub $inner);

        impl $name {
            pub const fn new(value: $inner) -> Self {
                Self(value)
            }

            pub const fn get(self) -> $inner {
                self.0
            }
        }

        impl ::core::fmt::Display for $name {
            fn fmt(&self, f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
                ::core::fmt::Display::fmt(&self.0, f)
            }
        }

        impl ::core::convert::From<$inner> for $name {
            fn from(value: $inner) -> Self {
                Self(value)
            }
        }
    };
}
