use crate::NeovimWriter;

use nvim_rs::Value;
use nvim_rs::{Buffer, Neovim, Tabpage, Window};
use std::vec::IntoIter;

pub struct RpcArgs(pub(super) IntoIter<Value>);

impl RpcArgs {
    pub(super) fn from_args(args: Vec<Value>) -> Self {
        Self(args.into_iter())
    }

    pub fn next_value(&mut self) -> Option<Value> {
        self.0.next()
    }

    pub fn next_buf<W: NeovimWriter>(&mut self, neovim: &Neovim<W>) -> Option<Buffer<W>> {
        self.next_value().map(|id| Buffer::new(id, neovim.clone()))
    }

    pub fn next_win<W: NeovimWriter>(&mut self, neovim: &Neovim<W>) -> Option<Window<W>> {
        self.next_value().map(|id| Window::new(id, neovim.clone()))
    }

    pub fn next_tab<W: NeovimWriter>(&mut self, neovim: &Neovim<W>) -> Option<Tabpage<W>> {
        self.next_value().map(|id| Tabpage::new(id, neovim.clone()))
    }

    pub fn next_string(&mut self) -> Option<String> {
        self.next_value().and_then(|value| {
            if let Value::String(value) = value
                && let Some(value) = value.into_str()
            {
                Some(value)
            } else {
                None
            }
        })
    }

    pub fn next_i64(&mut self) -> Option<i64> {
        self.next_value().and_then(|value| value.as_i64())
    }

    pub fn next_u64(&mut self) -> Option<u64> {
        self.next_value().and_then(|value| value.as_u64())
    }

    pub fn next_f64(&mut self) -> Option<f64> {
        self.next_value().and_then(|value| value.as_f64())
    }

    pub fn next_array(&mut self) -> Option<Vec<Value>> {
        self.next_value().and_then(|value| {
            if let Value::Array(value) = value {
                Some(value)
            } else {
                None
            }
        })
    }

    pub fn next_map(&mut self) -> Option<Vec<(Value, Value)>> {
        self.next_value().and_then(|value| {
            if let Value::Map(value) = value {
                Some(value)
            } else {
                None
            }
        })
    }

    pub fn next_bool(&mut self) -> Option<bool> {
        self.next_value().and_then(|value| {
            if let Value::Boolean(value) = value {
                Some(value)
            } else {
                None
            }
        })
    }
}
