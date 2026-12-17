// OXIDEBENCH-CANARY-d0420931d46e8d011a854641786ea52c
use markdown_toc::{Heading, Slugger, parse_headings, render_toc, slugify};

fn h(level: u8, text: &str) -> Heading {
    Heading {
        level,
        text: text.to_owned(),
    }
}

#[test]
fn heading_lines() {
    let md = "# One\n##Two\n### Three ###\n#### Four#\n####### Seven\n#\n## Hash # in text\ntext # not\n";
    assert_eq!(
        parse_headings(md),
        [
            h(1, "One"),
            h(3, "Three"),
            h(4, "Four#"),
            h(1, ""),
            h(2, "Hash # in text")
        ]
    );
}

#[test]
fn code_fences_hide_headings() {
    let md = "# Setup\n```sh\n# install deps\nmake\n```\n## Run\n```\n# still code\n";
    assert_eq!(parse_headings(md), [h(1, "Setup"), h(2, "Run")]);
}

#[test]
fn slugs() {
    assert_eq!(slugify("Hello, World!"), "hello-world");
    assert_eq!(slugify("my_function()"), "my_function");
    assert_eq!(slugify("Déjà Vu 2"), "déjà-vu-2");
    assert_eq!(slugify("a - b"), "a---b");
    let mut s = Slugger::new();
    assert_eq!(s.slug("Usage"), "usage");
    assert_eq!(s.slug("Install"), "install");
    assert_eq!(s.slug("usage"), "usage-1");
    assert_eq!(s.slug("Usage!"), "usage-2");
}

#[test]
fn toc_indents_from_shallowest_level() {
    let md = "## Intro\n### Details\n## Usage\n#### Deep\n";
    assert_eq!(
        render_toc(md, 6),
        "- [Intro](#intro)\n  - [Details](#details)\n- [Usage](#usage)\n    - [Deep](#deep)\n"
    );
    assert_eq!(render_toc("no headings", 6), "");
    assert_eq!(render_toc("### Only deep", 2), "");
}

#[test]
fn toc_slugs_count_skipped_headings() {
    let md = "# Guide\n## Setup\n### Usage\n## Usage\n## Usage\n";
    assert_eq!(
        render_toc(md, 2),
        "- [Guide](#guide)\n  - [Setup](#setup)\n  - [Usage](#usage-1)\n  - [Usage](#usage-2)\n"
    );
}
