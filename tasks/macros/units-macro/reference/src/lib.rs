//! `units!` declares physical quantities and their units as distinct types,
//! with conversions between every pair of units of the same quantity.

#[macro_export]
macro_rules! units {
    ($(quantity $q:ident { $($unit:ident : $sym:literal = $factor:literal),+ $(,)? })*) => {
        $(
            /// A quantity; its methods work in the first unit listed.
            #[derive(Debug, Clone, Copy, PartialEq, Eq)]
            pub struct $q;

            impl $q {
                /// Every unit symbol, in declaration order.
                pub const SYMBOLS: &'static [&'static str] = &[$($sym),+];

                /// Parses `"<number> <symbol>"` (one or more spaces between,
                /// surrounding whitespace ignored) into a value in the base
                /// unit's measure (value times the unit's factor).
                pub fn parse(s: &str) -> ::core::option::Option<f64> {
                    let mut parts = s.split_whitespace();
                    let n: f64 = parts.next()?.parse().ok()?;
                    let sym = parts.next()?;
                    if parts.next().is_some() {
                        return ::core::option::Option::None;
                    }
                    $(
                        if sym == $sym {
                            return ::core::option::Option::Some(n * $factor);
                        }
                    )+
                    ::core::option::Option::None
                }
            }

            $( $crate::units!(@unit $unit, $sym, $factor); )+
            $crate::units!(@pairs $($unit)+);
        )*
    };

    (@unit $unit:ident, $sym:literal, $factor:literal) => {
        #[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
        pub struct $unit(pub f64);

        impl $unit {
            pub const SYMBOL: &'static str = $sym;
            pub const FACTOR: f64 = $factor;

            /// The value in the quantity's base measure.
            pub fn to_base(self) -> f64 {
                self.0 * Self::FACTOR
            }
        }

        impl ::core::ops::Add for $unit {
            type Output = $unit;
            fn add(self, rhs: $unit) -> $unit {
                $unit(self.0 + rhs.0)
            }
        }

        impl ::core::ops::Sub for $unit {
            type Output = $unit;
            fn sub(self, rhs: $unit) -> $unit {
                $unit(self.0 - rhs.0)
            }
        }

        impl ::core::ops::Mul<f64> for $unit {
            type Output = $unit;
            fn mul(self, rhs: f64) -> $unit {
                $unit(self.0 * rhs)
            }
        }

        impl ::core::fmt::Display for $unit {
            fn fmt(&self, f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
                ::core::write!(f, "{} {}", self.0, $sym)
            }
        }
    };

    (@pairs $head:ident $($rest:ident)*) => {
        $(
            impl ::core::convert::From<$head> for $rest {
                fn from(v: $head) -> $rest {
                    $rest(v.0 * $head::FACTOR / $rest::FACTOR)
                }
            }
            impl ::core::convert::From<$rest> for $head {
                fn from(v: $rest) -> $head {
                    $head(v.0 * $rest::FACTOR / $head::FACTOR)
                }
            }
        )*
        $crate::units!(@pairs $($rest)*);
    };
    (@pairs) => {};
}
