//! `string_enum!`: fieldless enums backed by fixed strings.

use std::fmt;

/// Returned when a string names no variant.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParseEnumError {
    pub type_name: &'static str,
    pub input: String,
}

impl fmt::Display for ParseEnumError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "unknown {} variant: {:?}", self.type_name, self.input)
    }
}

impl std::error::Error for ParseEnumError {}

/// Counts the token trees it is given.
#[doc(hidden)]
#[macro_export]
macro_rules! __string_enum_count {
    () => { 0usize };
    ($head:tt $($tail:tt)*) => { 1usize + $crate::__string_enum_count!($($tail)*) };
}

/// Defines an enum whose variants map to fixed strings.
#[macro_export]
macro_rules! string_enum {
    (
        $(#[$meta:meta])*
        $vis:vis enum $name:ident {
            $( $(#[$vmeta:meta])* $variant:ident = $text:literal ),+ $(,)?
        }
    ) => {
        $(#[$meta])*
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
        $vis enum $name {
            $( $(#[$vmeta])* $variant ),+
        }

        impl $name {
            /// Number of variants.
            pub const COUNT: usize = $crate::__string_enum_count!($($variant)+);

            /// Every variant, in definition order.
            pub const ALL: [Self; Self::COUNT] = [$(Self::$variant),+];

            /// The variant's string.
            #[must_use]
            pub const fn as_str(self) -> &'static str {
                match self {
                    $(Self::$variant => $text),+
                }
            }

            /// Position in definition order.
            #[must_use]
            pub const fn index(self) -> usize {
                let mut i = 0;
                while i < Self::COUNT {
                    if Self::ALL[i] as usize == self as usize {
                        return i;
                    }
                    i += 1;
                }
                unreachable!()
            }
        }

        impl ::core::fmt::Display for $name {
            fn fmt(&self, f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
                f.write_str(self.as_str())
            }
        }

        impl ::core::str::FromStr for $name {
            type Err = $crate::ParseEnumError;

            fn from_str(s: &str) -> ::core::result::Result<Self, Self::Err> {
                match s {
                    $($text => Ok(Self::$variant),)+
                    _ => Err($crate::ParseEnumError {
                        type_name: stringify!($name),
                        input: s.to_owned(),
                    }),
                }
            }
        }
    };
}
