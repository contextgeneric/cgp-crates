//! Tests that run the three error backends side by side: each one's aggregate provider wired by
//! path and by bare keys, the same provider over each backend, and the formatted messages and
//! details that each one's standard-error provider raises and wraps.

pub mod integration;
