use std::fmt;

/// A required field was not set before `build`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MissingField(pub &'static str);

impl fmt::Display for MissingField {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "missing field `{}`", self.0)
    }
}

impl std::error::Error for MissingField {}
/// Picks a field's final value: the value set on the builder, else its
/// default, else a `MissingField` error.
#[doc(hidden)]
#[macro_export]
macro_rules! __builder_value {
    ($field:ident, $set:expr, ) => {
        match $set {
            ::core::option::Option::Some(v) => v,
            ::core::option::Option::None => {
                return ::core::result::Result::Err($crate::MissingField(stringify!($field)));
            }
        }
    };
    ($field:ident, $set:expr, $default:expr) => {
        match $set {
            ::core::option::Option::Some(v) => v,
            ::core::option::Option::None => $default,
        }
    };
}

/// Defines a struct and a builder for it.
#[macro_export]
macro_rules! builder {
    (
        $(#[$meta:meta])*
        $vis:vis struct $name:ident => $builder:ident {
            $(
                $(#[$fmeta:meta])*
                $fvis:vis $field:ident : $ty:ty $(= $default:expr)?
            ),+ $(,)?
        }
    ) => {
        $(#[$meta])*
        $vis struct $name {
            $( $(#[$fmeta])* $fvis $field: $ty, )+
        }

        #[derive(Default)]
        $vis struct $builder {
            $( $field: ::core::option::Option<$ty>, )+
        }

        impl $name {
            /// A builder with nothing set.
            #[must_use]
            pub fn builder() -> $builder {
                <$builder as ::core::default::Default>::default()
            }
        }

        impl $builder {
            $(
                #[must_use]
                pub fn $field(mut self, value: impl ::core::convert::Into<$ty>) -> Self {
                    self.$field = ::core::option::Option::Some(value.into());
                    self
                }
            )+

            /// Builds the value, or names the first required field not set.
            pub fn build(self) -> ::core::result::Result<$name, $crate::MissingField> {
                $( let $field = $crate::__builder_value!($field, self.$field, $($default)?); )+
                ::core::result::Result::Ok($name { $($field),+ })
            }
        }
    };
}
