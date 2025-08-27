pub use nvim_rs;

use futures::io::AsyncWrite;
use nvim_rs::{Neovim, Value};
use std::marker::PhantomData;

mod args;
pub use args::RpcArgs;

pub trait NeovimWriter: AsyncWrite + Send + Sync + Unpin + 'static {}

impl<T: AsyncWrite + Send + Sync + Unpin + 'static> NeovimWriter for T {}

pub trait NeovimHandler<W: NeovimWriter>: Send + Sync + Clone + 'static {
    fn new() -> Self;

    fn handle_request(
        &self,
        _name: &str,
        _args: RpcArgs,
        _neovim: Neovim<W>,
    ) -> impl Future<Output = Result<Value, Value>> + Send {
        async { Err(Value::from("Not implemented")) }
    }

    fn handle_notify(
        &self,
        _name: &str,
        _args: RpcArgs,
        _neovim: Neovim<W>,
    ) -> impl Future<Output = ()> + Send {
        async {}
    }
}

pub trait Namespace: Send + Sync + Clone + 'static {
    const NS: &str;
}

pub struct Router<W, T>(PhantomData<W>, T);

impl<W, T: Clone> Clone for Router<W, T> {
    fn clone(&self) -> Self {
        Self(PhantomData, self.1.clone())
    }

    fn clone_from(&mut self, source: &Self) {
        self.1.clone_from(&source.1);
    }
}

fn parse_namespace(name: &str) -> (&str, &str) {
    name.rsplit_once("::").unwrap_or((name, ""))
}

macro_rules! _impl_handler_for_router {
    ($( ($idx:tt, $ns:ident, $handler:ident), )*) => {
        impl<W, $( $ns, $handler, )* > Router<W, ( $( ($ns, $handler), )* )> {
            pub fn new(inner: ( $( ($ns, $handler), )* )) -> Self {
                Self(PhantomData, inner)
            }
        }

        impl<W, $( $ns, $handler, )* > nvim_rs::Handler for Router<W, ( $( ($ns, $handler), )* )>
            where
                W: NeovimWriter,
                $(
                    $ns: Namespace,
                    $handler: NeovimHandler<W>,
                )*
        {
            type Writer = W;

            async fn handle_request(
                &self,
                name: String,
                args: Vec<Value>,
                neovim: Neovim<Self::Writer>,
            ) -> Result<Value, Value> {
                let (ns, name) = parse_namespace(&name);
                let args = RpcArgs::from_args(args);

                $(
                    if ns == <$ns as Namespace>::NS {
                        let handler = &self.1.$idx.1;
                        return <$handler as NeovimHandler<W>>::handle_request(handler, name, args, neovim).await;
                    }
                )*

                Ok(Value::Nil)
            }

            async fn handle_notify(&self, name: String, args: Vec<Value>, neovim: Neovim<Self::Writer>) {
                let (ns, name) = parse_namespace(&name);
                let args = RpcArgs::from_args(args);

                $(
                    if ns == <$ns as Namespace>::NS {
                        let handler = &self.1.$idx.1;
                        <$handler as NeovimHandler<W>>::handle_notify(handler, name, args, neovim).await;
                        return;
                    }
                )*
            }
        }
    };
}

_impl_handler_for_router! { (0, N0, T0), }
_impl_handler_for_router! { (0, N0, T0), (1, N1, T1), }
_impl_handler_for_router! { (0, N0, T0), (1, N1, T1), (2, N2, T2), }
_impl_handler_for_router! { (0, N0, T0), (1, N1, T1), (2, N2, T2), (3, N3, T3), }
_impl_handler_for_router! { (0, N0, T0), (1, N1, T1), (2, N2, T2), (3, N3, T3), (4, N4, T4), }
_impl_handler_for_router! { (0, N0, T0), (1, N1, T1), (2, N2, T2), (3, N3, T3), (4, N4, T4), (5, N5, T5), }
_impl_handler_for_router! { (0, N0, T0), (1, N1, T1), (2, N2, T2), (3, N3, T3), (4, N4, T4), (5, N5, T5), (6, N6, T6), }
_impl_handler_for_router! { (0, N0, T0), (1, N1, T1), (2, N2, T2), (3, N3, T3), (4, N4, T4), (5, N5, T5), (6, N6, T6), (7, N7, T7), }
_impl_handler_for_router! { (0, N0, T0), (1, N1, T1), (2, N2, T2), (3, N3, T3), (4, N4, T4), (5, N5, T5), (6, N6, T6), (7, N7, T7), (8, N8, T8), }
_impl_handler_for_router! { (0, N0, T0), (1, N1, T1), (2, N2, T2), (3, N3, T3), (4, N4, T4), (5, N5, T5), (6, N6, T6), (7, N7, T7), (8, N8, T8), (9, N9, T9), }
_impl_handler_for_router! { (0, N0, T0), (1, N1, T1), (2, N2, T2), (3, N3, T3), (4, N4, T4), (5, N5, T5), (6, N6, T6), (7, N7, T7), (8, N8, T8), (9, N9, T9), (10, N10, T10), }
_impl_handler_for_router! { (0, N0, T0), (1, N1, T1), (2, N2, T2), (3, N3, T3), (4, N4, T4), (5, N5, T5), (6, N6, T6), (7, N7, T7), (8, N8, T8), (9, N9, T9), (10, N10, T10), (11, N11, T11), }
_impl_handler_for_router! { (0, N0, T0), (1, N1, T1), (2, N2, T2), (3, N3, T3), (4, N4, T4), (5, N5, T5), (6, N6, T6), (7, N7, T7), (8, N8, T8), (9, N9, T9), (10, N10, T10), (11, N11, T11), (12, N12, T12), }
_impl_handler_for_router! { (0, N0, T0), (1, N1, T1), (2, N2, T2), (3, N3, T3), (4, N4, T4), (5, N5, T5), (6, N6, T6), (7, N7, T7), (8, N8, T8), (9, N9, T9), (10, N10, T10), (11, N11, T11), (12, N12, T12), (13, N13, T13), }
_impl_handler_for_router! { (0, N0, T0), (1, N1, T1), (2, N2, T2), (3, N3, T3), (4, N4, T4), (5, N5, T5), (6, N6, T6), (7, N7, T7), (8, N8, T8), (9, N9, T9), (10, N10, T10), (11, N11, T11), (12, N12, T12), (13, N13, T13), (14, N14, T14), }
_impl_handler_for_router! { (0, N0, T0), (1, N1, T1), (2, N2, T2), (3, N3, T3), (4, N4, T4), (5, N5, T5), (6, N6, T6), (7, N7, T7), (8, N8, T8), (9, N9, T9), (10, N10, T10), (11, N11, T11), (12, N12, T12), (13, N13, T13), (14, N14, T14), (15, N15, T15), }
