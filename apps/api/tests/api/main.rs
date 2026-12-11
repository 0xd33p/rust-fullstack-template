#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::panic,
    reason = "test code: a panic is the failure signal"
)]

mod auth;
mod common;
mod errors;
mod tasks;
