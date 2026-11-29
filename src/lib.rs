//! # lopin - library of pipeline input
//!
//! `lopin` is a Query framework featuring a two-way pipeline and resources abstracted as stores. 
//!

mod core;
pub mod json;
pub mod remote;
pub mod sql;
pub mod util;

pub use core::*;
pub use sql::db;
