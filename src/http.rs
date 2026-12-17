use std::sync::OnceLock;

use futures::{AsyncReadExt as _, FutureExt as _, future::BoxFuture};
use gpui_kit::http_client::{
    AsyncBody, HttpClient, RedirectPolicy, Response, StatusCode, Url,
    http::{HeaderValue, Request},
};

static BLOCKING_CLIENT: OnceLock<reqwest::blocking::Client> = OnceLock::new();

pub fn blocking_client() -> &'static reqwest::blocking::Client {
    BLOCKING_CLIENT.get_or_init(|| {
        reqwest::blocking::Client::builder()
            .user_agent("Isekai/0.2.2")
            .build()
            .expect("reqwest blocking client builds")
    })
}

pub struct ReqwestHttpClient {
    user_agent: HeaderValue,
}

impl ReqwestHttpClient {
    pub fn new() -> Self {
        Self {
            user_agent: HeaderValue::from_static("Isekai/0.2.2"),
        }
    }
}

impl Default for ReqwestHttpClient {
    fn default() -> Self {
        Self::new()
    }
}

impl HttpClient for ReqwestHttpClient {
    fn user_agent(&self) -> Option<&HeaderValue> {
        Some(&self.user_agent)
    }

    fn proxy(&self) -> Option<&Url> {
        None
    }

    fn send(
        &self,
        mut req: Request<AsyncBody>,
    ) -> BoxFuture<'static, anyhow::Result<Response<AsyncBody>>> {
        async move {
            let mut body_bytes = Vec::new();
            let _ = req.body_mut().read_to_end(&mut body_bytes).await;
            let (parts, _) = req.into_parts();
            let (tx, rx) = futures::channel::oneshot::channel();
            std::thread::spawn(move || {
                let result = execute_blocking_request(parts, body_bytes);
                let _ = tx.send(result);
            });
            rx.await?
        }
        .boxed()
    }
}

fn execute_blocking_request(
    parts: gpui_kit::http_client::http::request::Parts,
    body_bytes: Vec<u8>,
) -> anyhow::Result<Response<AsyncBody>> {
    let url = parts.uri.to_string();
    let method = reqwest::Method::from_bytes(parts.method.as_str().as_bytes())?;
    let follow_redirects = parts
        .extensions
        .get::<RedirectPolicy>()
        .cloned()
        .unwrap_or(RedirectPolicy::FollowAll);

    let client = match follow_redirects {
        RedirectPolicy::NoFollow => reqwest::blocking::Client::builder()
            .user_agent("Isekai/0.2.2")
            .redirect(reqwest::redirect::Policy::none())
            .build()?,
        RedirectPolicy::FollowLimit(limit) => reqwest::blocking::Client::builder()
            .user_agent("Isekai/0.2.2")
            .redirect(reqwest::redirect::Policy::limited(limit as usize))
            .build()?,
        RedirectPolicy::FollowAll => blocking_client().clone(),
    };

    let mut builder = client.request(method, &url);
    for (name, value) in &parts.headers {
        if let Ok(val) = value.to_str() {
            builder = builder.header(name.as_str(), val);
        }
    }

    if !body_bytes.is_empty() {
        builder = builder.body(body_bytes);
    }

    let resp = builder.send()?;
    let status = StatusCode::from_u16(resp.status().as_u16())?;
    let mut response_builder = Response::builder().status(status);
    for (name, value) in resp.headers() {
        response_builder = response_builder.header(name.as_str(), value.as_bytes());
    }
    let bytes = resp.bytes()?.to_vec();
    Ok(response_builder.body(AsyncBody::from(bytes))?)
}
