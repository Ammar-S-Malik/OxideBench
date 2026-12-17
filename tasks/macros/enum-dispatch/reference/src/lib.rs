//! An `enum_dispatch!` macro: trait dispatch through an enum instead of `dyn`.

/// Defines a dispatching enum. See the task description.
#[macro_export]
macro_rules! enum_dispatch {
    (@ufcs $f:expr, $first:ident, ($($a:ident),*)) => {
        $f($first $(, $a)*)
    };
    (@call $s:expr, $trait:path, $m:ident, [$($var:ident : $vty:ty),*], $args:tt) => {
        match $s {
            $(Self::$var(inner) => $crate::enum_dispatch!(@ufcs <$vty as $trait>::$m, inner, $args),)*
        }
    };
    (@methods $trait:path; $vars:tt;) => {};
    (@methods $trait:path; $vars:tt;
        fn $m:ident(&self $(, $arg:ident : $aty:ty)* $(,)?) $(-> $ret:ty)?;
        $($rest:tt)*
    ) => {
        fn $m(&self $(, $arg: $aty)*) $(-> $ret)? {
            $crate::enum_dispatch!(@call self, $trait, $m, $vars, ($($arg),*))
        }
        $crate::enum_dispatch!(@methods $trait; $vars; $($rest)*);
    };
    (@methods $trait:path; $vars:tt;
        fn $m:ident(&mut self $(, $arg:ident : $aty:ty)* $(,)?) $(-> $ret:ty)?;
        $($rest:tt)*
    ) => {
        fn $m(&mut self $(, $arg: $aty)*) $(-> $ret)? {
            $crate::enum_dispatch!(@call self, $trait, $m, $vars, ($($arg),*))
        }
        $crate::enum_dispatch!(@methods $trait; $vars; $($rest)*);
    };
    (@impls $name:ident; $vars:tt;) => {};
    (@impls $name:ident; $vars:tt; impl $trait:path { $($body:tt)* } $($rest:tt)*) => {
        impl $trait for $name {
            $crate::enum_dispatch!(@methods $trait; $vars; $($body)*);
        }
        $crate::enum_dispatch!(@impls $name; $vars; $($rest)*);
    };
    (
        $(#[$meta:meta])*
        $vis:vis enum $name:ident {
            $($(#[$vmeta:meta])* $var:ident($vty:ty)),+ $(,)?
        }
        $($impls:tt)*
    ) => {
        $(#[$meta])*
        $vis enum $name {
            $($(#[$vmeta])* $var($vty),)+
        }

        impl $name {
            /// The name of the variant this value is.
            #[must_use]
            pub const fn variant_name(&self) -> &'static str {
                match self {
                    $(Self::$var(_) => ::core::stringify!($var),)+
                }
            }
        }

        $(
            impl ::core::convert::From<$vty> for $name {
                fn from(value: $vty) -> Self {
                    Self::$var(value)
                }
            }

            impl ::core::convert::TryFrom<$name> for $vty {
                type Error = $name;

                fn try_from(value: $name) -> ::core::result::Result<Self, $name> {
                    match value {
                        $name::$var(inner) => ::core::result::Result::Ok(inner),
                        other => ::core::result::Result::Err(other),
                    }
                }
            }
        )+

        $crate::enum_dispatch!(@impls $name; [$($var : $vty),+]; $($impls)*);
    };
}
