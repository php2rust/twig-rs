//! Port of twig/html-extra: the `data_uri`, `html_attr_merge` and
//! `html_attr_type` filters, the `html_classes`, `html_cva` and
//! `html_attr` functions, and the classes behind them (`Cva`,
//! `SeparatedTokenList`, `InlineStyle`).
//!
//! Upstream: none

pub mod callables;
pub mod cva;
pub mod extension;
pub mod functions;
pub mod html_attr;
pub mod php;
pub mod runtime;

pub use cva::Cva;
pub use extension::HtmlExtension;
pub use html_attr::{InlineStyle, SeparatedTokenList};
