use crate::rpc::mp::encode::primitive::Nil;
use crate::rpc::{Array, IntoResponse, Neovim};
use crate::{DispatchOutcome, Namespace, NeovimHandler, NeovimWriter, Params};

use std::convert::Infallible;

pub trait Dispatch<W: NeovimWriter>: Send + Sync {
    type Outcome: IntoResponse;

    fn request(
        &self,
        method: Option<(&str, &str)>,
        params: Array,
        nvim: Neovim<W>,
    ) -> impl Future<Output = Self::Outcome> + Send;

    fn notify(
        &self,
        method: Option<(&str, &str)>,
        params: Array,
        nvim: Neovim<W>,
    ) -> impl Future<Output = ()> + Send;
}

impl<W: NeovimWriter> Dispatch<W> for () {
    type Outcome = Result<Nil, Infallible>;

    async fn request(&self, _: Option<(&str, &str)>, _: Array, _: Neovim<W>) -> Self::Outcome {
        Ok(Nil)
    }

    async fn notify(&self, _: Option<(&str, &str)>, _: Array, _: Neovim<W>) {}
}

pub(super) async fn route_request<W, N, H, T>(
    handler: &H,
    remaining: T,
    method: Option<(&str, &str)>,
    params: Array,
    nvim: Neovim<W>,
) -> DispatchOutcome<H::Response, T::Outcome>
where
    W: NeovimWriter,
    N: Namespace,
    H: NeovimHandler<W>,
    T: Dispatch<W>,
{
    if let Some((ns, name)) = method
        && ns == N::NS
    {
        let params = H::Request::from_params(params);
        DispatchOutcome::MatchedNamespace(handler.handle_request(name, params, nvim).await)
    } else {
        DispatchOutcome::RemainingNamespaces(remaining.request(method, params, nvim).await)
    }
}

pub(super) async fn route_notification<W, N, H, T>(
    handler: &H,
    remaining: T,
    method: Option<(&str, &str)>,
    params: Array,
    nvim: Neovim<W>,
) where
    W: NeovimWriter,
    N: Namespace,
    H: NeovimHandler<W>,
    T: Dispatch<W>,
{
    if let Some((ns, name)) = method
        && ns == N::NS
    {
        let params = H::Notification::from_params(params);
        handler.handle_notify(name, params, nvim).await;
    } else {
        remaining.notify(method, params, nvim).await;
    }
}

fn method(method: &[u8]) -> Option<(&str, &str)> {
    let method = std::str::from_utf8(method).ok()?;
    Some(method.rsplit_once("::").unwrap_or((method, "")))
}

pub(super) async fn request<W: NeovimWriter, D: Dispatch<W>>(
    handlers: D,
    name: &[u8],
    params: Array,
    nvim: Neovim<W>,
) -> D::Outcome {
    handlers.request(method(name), params, nvim).await
}

pub(super) async fn notify<W: NeovimWriter, D: Dispatch<W>>(
    handlers: D,
    name: &[u8],
    params: Array,
    nvim: Neovim<W>,
) {
    handlers.notify(method(name), params, nvim).await;
}
