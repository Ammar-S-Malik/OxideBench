//! A `bitfield!` macro for packing small fields into one integer.

/// One field of a bitfield struct: `width` bits starting at bit `offset`
/// (bit 0 is the least significant).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Field {
    pub name: &'static str,
    pub offset: u32,
    pub width: u32,
}

/// Defines bitfield structs. See the task description.
#[macro_export]
macro_rules! bitfield {
    (@consts $off:expr;) => {};
    (@consts $off:expr; $(#[$fmeta:meta])* $field:ident : $width:expr, $($rest:tt)*) => {
        $(#[$fmeta])*
        pub const $field: $crate::Field = $crate::Field {
            name: ::core::stringify!($field),
            offset: $off,
            width: $width,
        };
        $crate::bitfield!(@consts $off + $width; $($rest)*);
    };
    () => {};
    (
        $(#[$meta:meta])*
        $vis:vis struct $name:ident($t:ty) {
            $($(#[$fmeta:meta])* $field:ident : $width:expr),* $(,)?
        }
        $($rest:tt)*
    ) => {
        $(#[$meta])*
        #[derive(Clone, Copy, PartialEq, Eq, Hash, Default)]
        $vis struct $name($t);

        impl $name {
            $crate::bitfield!(@consts 0; $($(#[$fmeta])* $field : $width,)*);

            /// Every field, lowest bits first.
            pub const FIELDS: &'static [$crate::Field] = &[$(Self::$field),*];

            #[must_use]
            pub const fn from_bits(bits: $t) -> Self {
                Self(bits)
            }

            #[must_use]
            pub const fn bits(self) -> $t {
                self.0
            }

            const fn mask(field: $crate::Field) -> $t {
                <$t>::MAX >> (<$t>::BITS - field.width)
            }

            #[must_use]
            pub const fn get(self, field: $crate::Field) -> $t {
                (self.0 >> field.offset) & Self::mask(field)
            }

            /// # Panics
            /// If `value` does not fit in the field.
            pub fn set(&mut self, field: $crate::Field, value: $t) {
                let mask = Self::mask(field);
                assert!(
                    value <= mask,
                    "value {} does not fit in field {}",
                    value,
                    field.name
                );
                self.0 = (self.0 & !(mask << field.offset)) | (value << field.offset);
            }

            /// # Panics
            /// If `value` does not fit in the field.
            #[must_use]
            pub fn with(mut self, field: $crate::Field, value: $t) -> Self {
                self.set(field, value);
                self
            }
        }

        impl ::core::fmt::Debug for $name {
            fn fmt(&self, f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
                let mut s = f.debug_struct(::core::stringify!($name));
                for field in Self::FIELDS {
                    s.field(field.name, &self.get(*field));
                }
                s.finish()
            }
        }

        $crate::bitfield!($($rest)*);
    };
}
