pub mod prelude;

use prelude::rpc;
use rpc::{Array, IntoResponse, Neovim};
use tokio::io::AsyncWrite;

use std::marker::PhantomData;

mod dispatch;

mod dispatch_outcome;
pub use dispatch_outcome::DispatchOutcome;

pub trait Params: Sized + Send {
    fn from_params(params: Array) -> Self;
}

impl Params for Array {
    fn from_params(params: Array) -> Self {
        params
    }
}

impl Params for () {
    fn from_params(_: Array) -> Self {}
}

impl<T: rpc::FromParams> Params for Result<T, rpc::DecodeError> {
    fn from_params(params: Array) -> Self {
        <T as rpc::FromParams>::from_params(params)
    }
}

pub trait NeovimWriter: AsyncWrite + Send + Unpin + 'static {}

impl<T: AsyncWrite + Send + Unpin + 'static> NeovimWriter for T {}

pub trait NeovimHandler<W: NeovimWriter>: Send + Sync + Clone + 'static {
    type Request: Params;
    type Response: IntoResponse;
    type Notification: Params;

    fn new() -> Self;

    fn handle_request(
        &self,
        name: &str,
        params: Self::Request,
        neovim: Neovim<W>,
    ) -> impl Future<Output = Self::Response> + Send;

    fn handle_notify(
        &self,
        _name: &str,
        _params: Self::Notification,
        _neovim: Neovim<W>,
    ) -> impl Future<Output = ()> + Send {
        async {}
    }
}

pub trait Namespace: Send + Sync + Clone + 'static {
    const NS: &str;
}

pub struct Router<W, T>(PhantomData<fn(W)>, T);

impl<W, T> Router<W, T> {
    pub fn new(inner: T) -> Self {
        Self(PhantomData, inner)
    }
}

impl<W, T: Clone> Clone for Router<W, T> {
    fn clone(&self) -> Self {
        Self(PhantomData, self.1.clone())
    }

    fn clone_from(&mut self, source: &Self) {
        self.1.clone_from(&source.1);
    }
}

macro_rules! _impl_handler_for_router {
    (($first_idx:tt, $first_lifetime:lifetime, $first_ns:ident, $first_handler:ident), $( ($idx:tt, $lifetime:lifetime, $ns:ident, $handler:ident), )*) => {
        impl<$first_lifetime, $( $lifetime, )* W, $first_ns, $first_handler, $( $ns, $handler, )*> dispatch::Dispatch<W>
            for (&$first_lifetime ($first_ns, $first_handler), $( &$lifetime ($ns, $handler), )*)
        where
            W: NeovimWriter,
            $first_ns: Namespace,
            $first_handler: NeovimHandler<W>,
            $( $ns: Namespace, $handler: NeovimHandler<W>, )*
        {
            type Outcome = DispatchOutcome<
                $first_handler::Response,
                <($( &$lifetime ($ns, $handler), )*) as dispatch::Dispatch<W>>::Outcome,
            >;

            async fn request(
                &self,
                method: Option<(&str, &str)>,
                params: Array,
                nvim: Neovim<W>,
            ) -> Self::Outcome {
                dispatch::route_request::<W, $first_ns, $first_handler, _>(
                    &self.0.1, ($( self.$idx, )*), method, params, nvim,
                ).await
            }

            async fn notify(
                &self,
                method: Option<(&str, &str)>,
                params: Array,
                nvim: Neovim<W>,
            ) {
                dispatch::route_notification::<W, $first_ns, $first_handler, _>(
                    &self.0.1, ($( self.$idx, )*), method, params, nvim,
                ).await;
            }
        }

        impl<W, $first_ns, $first_handler, $( $ns, $handler, )*> rpc::Handler<W>
            for Router<W, (($first_ns, $first_handler), $( ($ns, $handler), )*)>
        where
            W: NeovimWriter,
            $first_ns: Namespace,
            $first_handler: NeovimHandler<W>,
            $( $ns: Namespace, $handler: NeovimHandler<W>, )*
        {
            type Request = Array;
            type Response = <(
                &'static ($first_ns, $first_handler), $( &'static ($ns, $handler), )*
            ) as dispatch::Dispatch<W>>::Outcome;
            type Notification = Array;

            async fn on_request(
                &self,
                method: &[u8],
                params: Array,
                nvim: Neovim<W>,
            ) -> Self::Response {
                dispatch::request(
                    (&self.1.$first_idx, $( &self.1.$idx, )*), method, params, nvim,
                ).await
            }

            async fn on_notification(&self, method: &[u8], params: Array, nvim: Neovim<W>) {
                dispatch::notify(
                    (&self.1.$first_idx, $( &self.1.$idx, )*), method, params, nvim,
                ).await;
            }
        }
    };
}

_impl_handler_for_router! { (0, 't0, N0, T0), }
_impl_handler_for_router! { (0, 't0, N0, T0), (1, 't1, N1, T1), }
_impl_handler_for_router! { (0, 't0, N0, T0), (1, 't1, N1, T1), (2, 't2, N2, T2), }
_impl_handler_for_router! { (0, 't0, N0, T0), (1, 't1, N1, T1), (2, 't2, N2, T2), (3, 't3, N3, T3), }
_impl_handler_for_router! { (0, 't0, N0, T0), (1, 't1, N1, T1), (2, 't2, N2, T2), (3, 't3, N3, T3), (4, 't4, N4, T4), }
_impl_handler_for_router! { (0, 't0, N0, T0), (1, 't1, N1, T1), (2, 't2, N2, T2), (3, 't3, N3, T3), (4, 't4, N4, T4), (5, 't5, N5, T5), }
_impl_handler_for_router! { (0, 't0, N0, T0), (1, 't1, N1, T1), (2, 't2, N2, T2), (3, 't3, N3, T3), (4, 't4, N4, T4), (5, 't5, N5, T5), (6, 't6, N6, T6), }
_impl_handler_for_router! { (0, 't0, N0, T0), (1, 't1, N1, T1), (2, 't2, N2, T2), (3, 't3, N3, T3), (4, 't4, N4, T4), (5, 't5, N5, T5), (6, 't6, N6, T6), (7, 't7, N7, T7), }
_impl_handler_for_router! { (0, 't0, N0, T0), (1, 't1, N1, T1), (2, 't2, N2, T2), (3, 't3, N3, T3), (4, 't4, N4, T4), (5, 't5, N5, T5), (6, 't6, N6, T6), (7, 't7, N7, T7), (8, 't8, N8, T8), }
_impl_handler_for_router! { (0, 't0, N0, T0), (1, 't1, N1, T1), (2, 't2, N2, T2), (3, 't3, N3, T3), (4, 't4, N4, T4), (5, 't5, N5, T5), (6, 't6, N6, T6), (7, 't7, N7, T7), (8, 't8, N8, T8), (9, 't9, N9, T9), }
_impl_handler_for_router! { (0, 't0, N0, T0), (1, 't1, N1, T1), (2, 't2, N2, T2), (3, 't3, N3, T3), (4, 't4, N4, T4), (5, 't5, N5, T5), (6, 't6, N6, T6), (7, 't7, N7, T7), (8, 't8, N8, T8), (9, 't9, N9, T9), (10, 't10, N10, T10), }
_impl_handler_for_router! { (0, 't0, N0, T0), (1, 't1, N1, T1), (2, 't2, N2, T2), (3, 't3, N3, T3), (4, 't4, N4, T4), (5, 't5, N5, T5), (6, 't6, N6, T6), (7, 't7, N7, T7), (8, 't8, N8, T8), (9, 't9, N9, T9), (10, 't10, N10, T10), (11, 't11, N11, T11), }
_impl_handler_for_router! { (0, 't0, N0, T0), (1, 't1, N1, T1), (2, 't2, N2, T2), (3, 't3, N3, T3), (4, 't4, N4, T4), (5, 't5, N5, T5), (6, 't6, N6, T6), (7, 't7, N7, T7), (8, 't8, N8, T8), (9, 't9, N9, T9), (10, 't10, N10, T10), (11, 't11, N11, T11), (12, 't12, N12, T12), }
_impl_handler_for_router! { (0, 't0, N0, T0), (1, 't1, N1, T1), (2, 't2, N2, T2), (3, 't3, N3, T3), (4, 't4, N4, T4), (5, 't5, N5, T5), (6, 't6, N6, T6), (7, 't7, N7, T7), (8, 't8, N8, T8), (9, 't9, N9, T9), (10, 't10, N10, T10), (11, 't11, N11, T11), (12, 't12, N12, T12), (13, 't13, N13, T13), }
_impl_handler_for_router! { (0, 't0, N0, T0), (1, 't1, N1, T1), (2, 't2, N2, T2), (3, 't3, N3, T3), (4, 't4, N4, T4), (5, 't5, N5, T5), (6, 't6, N6, T6), (7, 't7, N7, T7), (8, 't8, N8, T8), (9, 't9, N9, T9), (10, 't10, N10, T10), (11, 't11, N11, T11), (12, 't12, N12, T12), (13, 't13, N13, T13), (14, 't14, N14, T14), }
_impl_handler_for_router! { (0, 't0, N0, T0), (1, 't1, N1, T1), (2, 't2, N2, T2), (3, 't3, N3, T3), (4, 't4, N4, T4), (5, 't5, N5, T5), (6, 't6, N6, T6), (7, 't7, N7, T7), (8, 't8, N8, T8), (9, 't9, N9, T9), (10, 't10, N10, T10), (11, 't11, N11, T11), (12, 't12, N12, T12), (13, 't13, N13, T13), (14, 't14, N14, T14), (15, 't15, N15, T15), }
