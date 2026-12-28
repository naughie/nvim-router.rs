use nvim_rpc_plugin::{Array, IntoResponse, Neovim};
use tokio::io::AsyncWrite;

pub trait NeovimWriter: AsyncWrite + Send + Unpin + 'static {}

impl<T: AsyncWrite + Send + Unpin + 'static> NeovimWriter for T {}

/// One namespace. Decode method-specific arguments inside the hook.
pub trait NeovimHandler<W: NeovimWriter>: Send + Sync + 'static {
    type Response: IntoResponse;

    fn handle_request(
        &self,
        name: &str,
        args: Array,
        nvim: Neovim<W>,
    ) -> impl Future<Output = Self::Response> + Send;

    fn handle_notify(
        &self,
        name: &str,
        args: Array,
        nvim: Neovim<W>,
    ) -> impl Future<Output = ()> + Send;
}
