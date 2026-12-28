use crate::{NeovimWriter, Route};

use nvim_rpc_plugin::{Array, Handler, Neovim};

#[derive(Default)]
pub struct Router<T = ()>(T);

impl<T> Router<T> {
    /// Adds a namespace and keeps the handler alive for the connection.
    pub fn route<H>(self, namespace: &'static str, handler: H) -> Router<(&'static str, H, T)> {
        Router((namespace, handler, self.0))
    }
}

fn method(name: &[u8]) -> Option<(&str, &str)> {
    let name = str::from_utf8(name).ok()?;
    Some(name.rsplit_once("::").unwrap_or((name, "")))
}

impl<W: NeovimWriter, T: Route<W>> Handler<W> for Router<T> {
    type Request = Array;
    type Notification = Array;
    type Response = T::Outcome;

    async fn on_request(&self, name: &[u8], args: Array, nvim: Neovim<W>) -> Self::Response {
        self.0.request(method(name), args, nvim).await
    }

    async fn on_notification(&self, name: &[u8], args: Array, nvim: Neovim<W>) {
        self.0.notify(method(name), args, nvim).await;
    }
}
