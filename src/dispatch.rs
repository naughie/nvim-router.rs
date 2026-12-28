use crate::{DispatchOutcome, NeovimHandler, NeovimWriter};

use nvim_rpc_plugin::mp::encode::primitive::Nil;
use nvim_rpc_plugin::{Array, IntoResponse, Neovim};

pub trait Route<W: NeovimWriter>: Send + Sync + 'static {
    type Outcome: IntoResponse;

    fn request(
        &self,
        method: Option<(&str, &str)>,
        args: Array,
        nvim: Neovim<W>,
    ) -> impl Future<Output = Self::Outcome> + Send;

    fn notify(
        &self,
        method: Option<(&str, &str)>,
        args: Array,
        nvim: Neovim<W>,
    ) -> impl Future<Output = ()> + Send;
}

impl<W: NeovimWriter> Route<W> for () {
    type Outcome = Result<Nil, &'static str>;

    async fn request(&self, _: Option<(&str, &str)>, _: Array, _: Neovim<W>) -> Self::Outcome {
        Err("Unknown RPC namespace")
    }

    async fn notify(&self, _: Option<(&str, &str)>, _: Array, _: Neovim<W>) {}
}

impl<W, H, T> Route<W> for (&'static str, H, T)
where
    W: NeovimWriter,
    H: NeovimHandler<W>,
    T: Route<W>,
{
    type Outcome = DispatchOutcome<H::Response, T::Outcome>;

    async fn request(
        &self,
        method: Option<(&str, &str)>,
        args: Array,
        nvim: Neovim<W>,
    ) -> Self::Outcome {
        let (namespace, handler, remaining) = self;
        if let Some((ns, name)) = method
            && ns == *namespace
        {
            DispatchOutcome::MatchedNamespace(handler.handle_request(name, args, nvim).await)
        } else {
            DispatchOutcome::RemainingNamespaces(remaining.request(method, args, nvim).await)
        }
    }

    async fn notify(&self, method: Option<(&str, &str)>, args: Array, nvim: Neovim<W>) {
        let (namespace, handler, remaining) = self;
        if let Some((ns, name)) = method
            && ns == *namespace
        {
            handler.handle_notify(name, args, nvim).await;
        } else {
            remaining.notify(method, args, nvim).await;
        }
    }
}
