// OXIDEBENCH-CANARY-8699c6e4348adc679cb5f8971313a66c
use std::collections::HashSet;
use std::str::FromStr;

use string_enum::{ParseEnumError, string_enum};

string_enum! {
    /// Colors.
    #[derive(PartialOrd, Ord)]
    pub enum Color {
        Red = "red",
        /// A darker blue.
        DarkBlue = "dark-blue",
        Green = "green",
    }
}

mod inner {
    string_enum::string_enum! {
        pub(crate) enum Single { Only = "only" }
    }
}

string_enum! {
    enum Dir {
        North = "N",
        East = "E",
        South = "S",
        West = "W",
    }
}

#[test]
fn strings_and_display() {
    assert_eq!(Color::Red.as_str(), "red");
    assert_eq!(Color::DarkBlue.to_string(), "dark-blue");
    assert_eq!(format!("[{}]", Color::Green), "[green]");
    assert_eq!(format!("{:?}", Color::DarkBlue), "DarkBlue");
}

#[test]
fn all_count_and_index() {
    assert_eq!(Color::COUNT, 3);
    let all: [Color; 3] = Color::ALL;
    assert_eq!(all, [Color::Red, Color::DarkBlue, Color::Green]);
    assert_eq!(Color::Green.index(), 2);
    assert_eq!(Dir::COUNT, 4);
    let idx: Vec<usize> = Dir::ALL.iter().map(|d| d.index()).collect();
    assert_eq!(idx, [0, 1, 2, 3]);
    assert_eq!(inner::Single::COUNT, 1);
    assert_eq!(inner::Single::ALL[0].as_str(), "only");
}

#[test]
fn const_contexts() {
    const NAME: &str = Color::DarkBlue.as_str();
    const POS: usize = Dir::South.index();
    assert_eq!(NAME, "dark-blue");
    assert_eq!(POS, 2);
}

#[test]
fn parses_exact_strings() {
    assert_eq!("green".parse::<Color>(), Ok(Color::Green));
    assert_eq!(Color::from_str("dark-blue"), Ok(Color::DarkBlue));
    assert_eq!("W".parse::<Dir>(), Ok(Dir::West));
    for c in Color::ALL {
        assert_eq!(c.as_str().parse::<Color>(), Ok(c));
    }
}

#[test]
fn unknown_strings_are_errors() {
    let err = "Red".parse::<Color>().unwrap_err();
    assert_eq!(
        err,
        ParseEnumError {
            type_name: "Color",
            input: "Red".to_owned()
        }
    );
    assert_eq!(err.to_string(), "unknown Color variant: \"Red\"");
    assert!(" red".parse::<Color>().is_err());
    assert_eq!("x".parse::<Dir>().unwrap_err().type_name, "Dir");
}

#[test]
fn derives_and_user_attributes() {
    let set: HashSet<Color> = Color::ALL.into_iter().collect();
    assert_eq!(set.len(), 3);
    let c = Color::Red;
    let d = c;
    assert_eq!(c, d);
    assert!(Color::Red < Color::Green);
    let mut v = vec![Color::Green, Color::Red, Color::DarkBlue];
    v.sort();
    assert_eq!(v, Color::ALL);
}
