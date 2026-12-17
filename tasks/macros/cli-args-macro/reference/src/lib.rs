//! `cli_args!`: declare a struct of command-line options and get a parser
//! for it.

use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ArgError {
    /// `--help` or `-h` was given; holds the help text.
    Help(String),
    /// A flag that no field matches, as written.
    UnknownFlag(String),
    /// An option at the end of the arguments with no value, as written.
    MissingValue(String),
    /// A required option that was never given (the field name).
    MissingRequired(&'static str),
    /// A value that didn't parse, or a value given to a bool flag.
    BadValue { flag: String, value: String },
    /// An argument that doesn't start with `-`.
    Positional(String),
}

impl fmt::Display for ArgError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Help(h) => f.write_str(h),
            Self::UnknownFlag(a) => write!(f, "unknown flag {a}"),
            Self::MissingValue(a) => write!(f, "{a} needs a value"),
            Self::MissingRequired(n) => write!(f, "--{} is required", n.replace('_', "-")),
            Self::BadValue { flag, value } => write!(f, "bad value {value:?} for {flag}"),
            Self::Positional(a) => write!(f, "unexpected argument {a}"),
        }
    }
}

impl std::error::Error for ArgError {}

#[doc(hidden)]
#[must_use]
pub fn __long(field: &str) -> String {
    format!("--{}", field.replace('_', "-"))
}

#[doc(hidden)]
pub fn __value(
    key: &str,
    inline: Option<String>,
    args: &[String],
    i: &mut usize,
) -> Result<String, ArgError> {
    if let Some(v) = inline {
        return Ok(v);
    }
    let v = args
        .get(*i)
        .cloned()
        .ok_or_else(|| ArgError::MissingValue(key.to_string()))?;
    *i += 1;
    Ok(v)
}

#[doc(hidden)]
pub fn __parse<T: std::str::FromStr>(key: &str, value: String) -> Result<T, ArgError> {
    value.parse().map_err(|_| ArgError::BadValue {
        flag: key.to_string(),
        value,
    })
}

/// Declares a struct of command-line options and generates
/// `parse(args) -> Result<Self, ArgError>` and `help() -> String` for it.
#[macro_export]
macro_rules! cli_args {
    (
        $(#[$meta:meta])*
        $vis:vis struct $name:ident { $($body:tt)* }
    ) => {
        $crate::cli_args!(@parse [$(#[$meta])*] [$vis] $name [] $($body)*);
    };

    // bool flag
    (@parse $m:tt $v:tt $name:ident [$($done:tt)*]
        $(#[short = $s:literal])? $f:ident : bool $(, $($rest:tt)*)?) => {
        $crate::cli_args!(@parse $m $v $name
            [$($done)* {$f, flag, bool, bool, [$($s)?], []}] $($($rest)*)?);
    };
    // Option<T>
    (@parse $m:tt $v:tt $name:ident [$($done:tt)*]
        $(#[short = $s:literal])? $f:ident : Option<$t:ty> $(, $($rest:tt)*)?) => {
        $crate::cli_args!(@parse $m $v $name
            [$($done)* {$f, opt, Option<$t>, $t, [$($s)?], []}] $($($rest)*)?);
    };
    // Vec<T>
    (@parse $m:tt $v:tt $name:ident [$($done:tt)*]
        $(#[short = $s:literal])? $f:ident : Vec<$t:ty> $(, $($rest:tt)*)?) => {
        $crate::cli_args!(@parse $m $v $name
            [$($done)* {$f, many, Vec<$t>, $t, [$($s)?], []}] $($($rest)*)?);
    };
    // T = default
    (@parse $m:tt $v:tt $name:ident [$($done:tt)*]
        $(#[short = $s:literal])? $f:ident : $t:ty = $d:expr $(, $($rest:tt)*)?) => {
        $crate::cli_args!(@parse $m $v $name
            [$($done)* {$f, default, $t, $t, [$($s)?], [$d]}] $($($rest)*)?);
    };
    // required T
    (@parse $m:tt $v:tt $name:ident [$($done:tt)*]
        $(#[short = $s:literal])? $f:ident : $t:ty $(, $($rest:tt)*)?) => {
        $crate::cli_args!(@parse $m $v $name
            [$($done)* {$f, required, $t, $t, [$($s)?], []}] $($($rest)*)?);
    };

    // everything parsed
    (@parse [$($meta:tt)*] [$vis:vis] $name:ident
        [$({$f:ident, $kind:ident, $fty:ty, $ity:ty, [$($s:literal)?], [$($d:expr)?]})*]) => {
        $($meta)*
        $vis struct $name {
            $(pub $f: $fty,)*
        }

        impl $name {
            /// Parses arguments (without the program name).
            ///
            /// # Errors
            /// See [`ArgError`]($crate::ArgError).
            pub fn parse<I, S>(args: I) -> ::std::result::Result<Self, $crate::ArgError>
            where
                I: ::std::iter::IntoIterator<Item = S>,
                S: ::std::convert::AsRef<str>,
            {
                $(let mut $f: $crate::cli_args!(@slot $kind, $fty, $ity) = $crate::cli_args!(@init $kind);)*
                let args: ::std::vec::Vec<::std::string::String> =
                    args.into_iter().map(|a| a.as_ref().to_string()).collect();
                let mut i = 0;
                while i < args.len() {
                    let arg = args[i].clone();
                    i += 1;
                    if arg == "--help" || arg == "-h" {
                        return Err($crate::ArgError::Help(Self::help()));
                    }
                    if !arg.starts_with('-') {
                        return Err($crate::ArgError::Positional(arg));
                    }
                    let (key, inline) = match arg.split_once('=') {
                        Some((k, v)) if arg.starts_with("--") => (k.to_string(), Some(v.to_string())),
                        _ => (arg.clone(), None),
                    };
                    $(
                        if key == $crate::__long(stringify!($f)) $(|| key == concat!("-", $s))? {
                            $crate::cli_args!(@take $kind $f, $ity, key inline args i);
                            continue;
                        }
                    )*
                    return Err($crate::ArgError::UnknownFlag(arg));
                }
                Ok(Self {
                    $($f: $crate::cli_args!(@finish $kind $f [$($d)?]),)*
                })
            }

            /// The help text: a usage line, then one line per option.
            #[must_use]
            pub fn help() -> ::std::string::String {
                let mut out = format!("Usage: {} [OPTIONS]\nOptions:\n", stringify!($name));
                $(
                    out.push_str("  ");
                    $(out.push_str(concat!("-", $s, ", "));)?
                    out.push_str(&$crate::__long(stringify!($f)));
                    out.push_str(&$crate::cli_args!(@help $kind $ity));
                    out.push('\n');
                )*
                out
            }
        }
    };

    (@slot flag, $fty:ty, $ity:ty) => { bool };
    (@slot many, $fty:ty, $ity:ty) => { $fty };
    (@slot $kind:ident, $fty:ty, $ity:ty) => { ::std::option::Option<$ity> };

    (@init flag) => { false };
    (@init many) => { ::std::vec::Vec::new() };
    (@init $kind:ident) => { ::std::option::Option::None };

    (@take flag $f:ident, $ity:ty, $key:ident $inline:ident $args:ident $i:ident) => {
        if let Some(value) = $inline {
            return Err($crate::ArgError::BadValue { flag: $key, value });
        }
        $f = true;
    };
    (@take many $f:ident, $ity:ty, $key:ident $inline:ident $args:ident $i:ident) => {
        let value = $crate::__value(&$key, $inline, &$args, &mut $i)?;
        $f.push($crate::__parse::<$ity>(&$key, value)?);
    };
    (@take $kind:ident $f:ident, $ity:ty, $key:ident $inline:ident $args:ident $i:ident) => {
        let value = $crate::__value(&$key, $inline, &$args, &mut $i)?;
        $f = Some($crate::__parse::<$ity>(&$key, value)?);
    };

    (@finish required $f:ident []) => {
        $f.ok_or($crate::ArgError::MissingRequired(stringify!($f)))?
    };
    (@finish default $f:ident [$d:expr]) => { $f.unwrap_or_else(|| $d) };
    (@finish $kind:ident $f:ident []) => { $f };

    (@help flag $ity:ty) => { ::std::string::String::new() };
    (@help many $ity:ty) => { format!(" <{}>...", stringify!($ity)) };
    (@help required $ity:ty) => { format!(" <{}> (required)", stringify!($ity)) };
    (@help $kind:ident $ity:ty) => { format!(" <{}>", stringify!($ity)) };
}
