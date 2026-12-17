// OXIDEBENCH-CANARY-a054634ea9ad5bfd8e5f81eff5efbf5e
use cli_args_macro::{ArgError, cli_args};

cli_args! {
    /// Options for a greeter.
    #[derive(Debug, Clone, PartialEq)]
    pub struct Opts {
        #[short = 'v']
        verbose: bool,
        #[short = 'n']
        name: String = String::from("world"),
        count: u32,
        tags: Vec<String>,
        max_width: Option<u16>,
        dry_run: bool,
        #[short = 'r']
        ratio: f64 = 0.5
    }
}

cli_args! {
    struct Empty {}
}

mod inner {
    cli_args_macro::cli_args! {
        pub(crate) struct Small {
            level: u8 = 3,
        }
    }
}

fn parse(args: &[&str]) -> Result<Opts, ArgError> {
    Opts::parse(args)
}

#[test]
fn defaults_and_required() {
    let o = parse(&["--count", "3"]).unwrap();
    assert_eq!(
        o,
        Opts {
            verbose: false,
            name: "world".into(),
            count: 3,
            tags: vec![],
            max_width: None,
            dry_run: false,
            ratio: 0.5,
        }
    );
    assert_eq!(parse(&[]), Err(ArgError::MissingRequired("count")));
}

#[test]
fn long_short_and_inline_values() {
    let o = parse(&[
        "-v",
        "--name=Ada",
        "--count",
        "7",
        "--tags",
        "a",
        "--tags=b",
        "--max-width",
        "80",
        "--dry-run",
        "-r",
        "-1.5",
    ])
    .unwrap();
    assert!(o.verbose && o.dry_run);
    assert_eq!(o.name, "Ada");
    assert_eq!(o.count, 7);
    assert_eq!(o.tags, ["a", "b"]);
    assert_eq!(o.max_width, Some(80));
    assert!((o.ratio + 1.5).abs() < 1e-9, "values may start with '-'");
    let o = parse(&["-n", "Bob", "--count=1", "--name", "Cy"]).unwrap();
    assert_eq!(o.name, "Cy", "the last value wins");
}

#[test]
fn errors() {
    assert_eq!(
        parse(&["--count", "x"]),
        Err(ArgError::BadValue {
            flag: "--count".into(),
            value: "x".into()
        })
    );
    assert_eq!(
        parse(&["--count", "1", "--max-width=-3"]),
        Err(ArgError::BadValue {
            flag: "--max-width".into(),
            value: "-3".into()
        })
    );
    assert_eq!(
        parse(&["--count", "1", "--nope"]),
        Err(ArgError::UnknownFlag("--nope".into()))
    );
    assert_eq!(
        parse(&["--count", "1", "-x"]),
        Err(ArgError::UnknownFlag("-x".into()))
    );
    assert_eq!(
        parse(&["--count", "1", "--max_width", "3"]),
        Err(ArgError::UnknownFlag("--max_width".into())),
        "underscores become dashes"
    );
    assert_eq!(
        parse(&["--count", "1", "--name"]),
        Err(ArgError::MissingValue("--name".into()))
    );
    assert_eq!(
        parse(&["--count", "1", "-n"]),
        Err(ArgError::MissingValue("-n".into()))
    );
    assert_eq!(
        parse(&["--count", "1", "--verbose=yes"]),
        Err(ArgError::BadValue {
            flag: "--verbose".into(),
            value: "yes".into()
        })
    );
    assert_eq!(
        parse(&["file.txt"]),
        Err(ArgError::Positional("file.txt".into()))
    );
}

#[test]
fn help() {
    let expected = "\
Usage: Opts [OPTIONS]
Options:
  -v, --verbose
  -n, --name <String>
  --count <u32> (required)
  --tags <String>...
  --max-width <u16>
  --dry-run
  -r, --ratio <f64>
";
    assert_eq!(Opts::help(), expected);
    assert_eq!(
        parse(&["--count", "1", "--help"]),
        Err(ArgError::Help(expected.into()))
    );
    assert_eq!(parse(&["-h"]), Err(ArgError::Help(expected.into())));
    assert_eq!(Empty::help(), "Usage: Empty [OPTIONS]\nOptions:\n");
}

#[test]
fn other_structs() {
    assert!(Empty::parse(Vec::<String>::new()).is_ok());
    assert_eq!(
        Empty::parse(["--x"]).err(),
        Some(ArgError::UnknownFlag("--x".into()))
    );
    let s = inner::Small::parse(vec![String::from("--level"), String::from("9")]).unwrap();
    assert_eq!(s.level, 9);
    assert_eq!(inner::Small::parse([""; 0]).unwrap().level, 3);
}

#[test]
fn errors_display() {
    let e = parse(&[]).unwrap_err();
    assert_eq!(e.to_string(), "--count is required");
    let boxed: Box<dyn std::error::Error> = Box::new(e);
    assert!(!boxed.to_string().is_empty());
}
