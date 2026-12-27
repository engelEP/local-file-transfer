//! File transfer server for the local network.
//!
//! Allowed dependencies: `http → services → domain`.

pub mod config;
pub mod domain;
pub mod error;
pub mod http;
pub mod net;
pub mod services;
