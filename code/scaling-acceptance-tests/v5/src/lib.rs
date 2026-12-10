//! A greeting service, tested from the outside with specifications.
//!
//! - `domain` holds the essential complexity: what greeting means.
//! - `adapters` connect the domain to the outside world (HTTP for now).
//! - `specifications` describe the behaviour, whatever the adapter.

pub mod adapters;
pub mod domain;
pub mod specifications;
