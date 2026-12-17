//! `newtype!`: declare wrapper types and pick the trait impls they forward
//! to the wrapped value.

/// Defines one or more newtypes. See the task description for the syntax.
#[macro_export]
macro_rules! newtype {
    (@impl $name:ident, $inner:ty, Add) => {
        impl ::core::ops::Add for $name {
            type Output = $name;
            fn add(self, rhs: $name) -> $name {
                $name(self.0 + rhs.0)
            }
        }
        impl ::core::ops::AddAssign for $name {
            fn add_assign(&mut self, rhs: $name) {
                self.0 += rhs.0;
            }
        }
    };
    (@impl $name:ident, $inner:ty, Sub) => {
        impl ::core::ops::Sub for $name {
            type Output = $name;
            fn sub(self, rhs: $name) -> $name {
                $name(self.0 - rhs.0)
            }
        }
        impl ::core::ops::SubAssign for $name {
            fn sub_assign(&mut self, rhs: $name) {
                self.0 -= rhs.0;
            }
        }
    };
    (@impl $name:ident, $inner:ty, Mul) => {
        impl ::core::ops::Mul for $name {
            type Output = $name;
            fn mul(self, rhs: $name) -> $name {
                $name(self.0 * rhs.0)
            }
        }
    };
    (@impl $name:ident, $inner:ty, Mul<$rhs:ty>) => {
        impl ::core::ops::Mul<$rhs> for $name {
            type Output = $name;
            fn mul(self, rhs: $rhs) -> $name {
                $name(self.0 * rhs)
            }
        }
    };
    (@impl $name:ident, $inner:ty, Div) => {
        impl ::core::ops::Div for $name {
            type Output = $name;
            fn div(self, rhs: $name) -> $name {
                $name(self.0 / rhs.0)
            }
        }
    };
    (@impl $name:ident, $inner:ty, Div<$rhs:ty>) => {
        impl ::core::ops::Div<$rhs> for $name {
            type Output = $name;
            fn div(self, rhs: $rhs) -> $name {
                $name(self.0 / rhs)
            }
        }
    };
    (@impl $name:ident, $inner:ty, Neg) => {
        impl ::core::ops::Neg for $name {
            type Output = $name;
            fn neg(self) -> $name {
                $name(-self.0)
            }
        }
    };
    (@impl $name:ident, $inner:ty, Display) => {
        impl ::core::fmt::Display for $name {
            fn fmt(&self, f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
                ::core::fmt::Display::fmt(&self.0, f)
            }
        }
    };
    (@impl $name:ident, $inner:ty, Display($fmt:literal)) => {
        impl ::core::fmt::Display for $name {
            fn fmt(&self, f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
                ::core::write!(f, $fmt, self.0)
            }
        }
    };
    (@impl $name:ident, $inner:ty, From) => {
        impl ::core::convert::From<$inner> for $name {
            fn from(v: $inner) -> $name {
                $name(v)
            }
        }
        impl ::core::convert::From<$name> for $inner {
            fn from(v: $name) -> $inner {
                v.0
            }
        }
    };
    (@impl $name:ident, $inner:ty, Deref) => {
        impl ::core::ops::Deref for $name {
            type Target = $inner;
            fn deref(&self) -> &$inner {
                &self.0
            }
        }
    };
    (@impl $name:ident, $inner:ty, AsRef) => {
        impl ::core::convert::AsRef<$inner> for $name {
            fn as_ref(&self) -> &$inner {
                &self.0
            }
        }
    };
    (@impl $name:ident, $inner:ty, FromStr) => {
        impl ::core::str::FromStr for $name {
            type Err = <$inner as ::core::str::FromStr>::Err;
            fn from_str(s: &str) -> ::core::result::Result<$name, Self::Err> {
                <$inner as ::core::str::FromStr>::from_str(s).map($name)
            }
        }
    };
    (@impl $name:ident, $inner:ty, Sum) => {
        impl ::core::iter::Sum for $name {
            fn sum<I: ::core::iter::Iterator<Item = $name>>(iter: I) -> $name {
                $name(iter.map(|x| x.0).sum())
            }
        }
    };
    (@impl $name:ident, $inner:ty, $($other:tt)*) => {
        ::core::compile_error!(::core::concat!(
            "newtype!: unsupported trait `",
            ::core::stringify!($($other)*),
            "`"
        ));
    };
    () => {};
    (
        $(#[$m:meta])*
        $vis:vis struct $name:ident ( $fvis:vis $inner:ty )
        $(: $($tr:ident $(< $rhs:ty >)? $(( $fmt:literal ))?),+ $(,)?)? ;
        $($rest:tt)*
    ) => {
        $(#[$m])*
        $vis struct $name($fvis $inner);
        $($($crate::newtype!(@impl $name, $inner, $tr $(< $rhs >)? $(( $fmt ))?);)+)?
        $crate::newtype!($($rest)*);
    };
}
