use std::collections::HashMap;

#[derive(Debug, Clone, Default)]
pub struct Request {
    pub path: String,
    pub query: HashMap<String, String>,
    pub headers: Vec<(String, String)>,
    pub body: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Response {
    pub status: u16,
    pub body: String,
}

/// Why an extractor could not be built from a request.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Rejection {
    pub status: u16,
    pub message: String,
}

/// A value a handler can take as an argument.
pub trait FromRequest: Sized {
    fn from_request(req: &Request) -> Result<Self, Rejection>;
}

/// The request body.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Body(pub String);

impl FromRequest for Body {
    fn from_request(req: &Request) -> Result<Self, Rejection> {
        Ok(Self(req.body.clone()))
    }
}

/// All query parameters.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Query(pub HashMap<String, String>);

impl FromRequest for Query {
    fn from_request(req: &Request) -> Result<Self, Rejection> {
        Ok(Self(req.query.clone()))
    }
}

/// The request body parsed as a whole number.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Number(pub i64);

impl FromRequest for Number {
    fn from_request(req: &Request) -> Result<Self, Rejection> {
        req.body.trim().parse().map(Self).map_err(|_| Rejection {
            status: 400,
            message: format!("not a number: {:?}", req.body),
        })
    }
}

/// An optional extractor never rejects: it is `None` when the inner one would.
impl<T: FromRequest> FromRequest for Option<T> {
    fn from_request(req: &Request) -> Result<Self, Rejection> {
        Ok(T::from_request(req).ok())
    }
}

/// A value a handler can return.
pub trait IntoResponse {
    fn into_response(self) -> Response;
}

impl IntoResponse for Response {
    fn into_response(self) -> Response {
        self
    }
}

impl IntoResponse for String {
    fn into_response(self) -> Response {
        Response {
            status: 200,
            body: self,
        }
    }
}

impl IntoResponse for &'static str {
    fn into_response(self) -> Response {
        self.to_string().into_response()
    }
}

/// Something that can answer a request. `Args` is a marker that lets one
/// type implement `Handler` for several argument lists.
pub trait Handler<Args>: Send + Sync + 'static {
    fn call(&self, req: &Request) -> Response;
}

/// Maps paths to handlers.
#[derive(Default)]
pub struct Router {}

impl Router {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    #[must_use]
    pub fn route<H, Args>(self, path: &str, handler: H) -> Self
    where
        H: Handler<Args>,
    {
        let _ = (path, handler);
        todo!()
    }

    #[must_use]
    pub fn handle(&self, req: &Request) -> Response {
        let _ = req;
        todo!()
    }
}
