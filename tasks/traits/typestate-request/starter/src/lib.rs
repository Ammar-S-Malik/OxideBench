//! A request builder whose type tracks which parts have been set, so that
//! `build` only exists once a method and a URL are chosen, and `body` only
//! for methods that carry one.

use std::fmt;

/// An HTTP method, as a type.
pub trait Method {
    const NAME: &'static str;
}

/// Methods that may carry a body.
pub trait BodyMethod: Method {}

pub struct Get;
pub struct Post;
pub struct Put;
pub struct Delete;

impl Method for Get {
    const NAME: &'static str = "GET";
}
impl Method for Post {
    const NAME: &'static str = "POST";
}
impl Method for Put {
    const NAME: &'static str = "PUT";
}
impl Method for Delete {
    const NAME: &'static str = "DELETE";
}
impl BodyMethod for Post {}
impl BodyMethod for Put {}

/// No method chosen yet.
pub struct NoMethod;
/// No URL given yet.
pub struct NoUrl;

/// A parsed `http://` or `https://` URL.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Url {
    pub https: bool,
    /// Host, with `:port` if one was given.
    pub host: String,
    /// Starts with `/`; `/` if the URL had no path.
    pub path: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Request {
    pub method: &'static str,
    pub url: Url,
    /// `path` plus any query string.
    pub target: String,
    pub headers: Vec<(String, String)>,
    pub body: Option<String>,
}

/// Builds a `Request`. `M` is `NoMethod` or a `Method` type; `U` is `NoUrl`
/// or `Url`.
pub struct Builder<M, U> {
    method: M,
    url: U,
    query: Vec<(String, String)>,
    headers: Vec<(String, String)>,
    body: Option<String>,
}

impl Url {
    /// Parses `http[s]://host[:port][/path]`. The host must be non-empty and
    /// contain no spaces.
    ///
    /// # Errors
    /// A short reason.
    pub fn parse(s: &str) -> Result<Url, String> {
        let _ = s;
        todo!()
    }
}

// TODO: the builder's methods and `Display for Request`.
