//! A standalone session controller with interchangeable transport and page rendering.
#![forbid(unsafe_code)]
pub mod checks;
pub mod demo;
pub mod nav;
pub mod net;
pub mod page;
pub type Result<T> = std::result::Result<T, String>;

pub mod bridge;
pub mod live;

/// Waypoint host adapter for the Rustium embedding API.
pub mod rustium;

pub mod filter;
pub mod media;
pub mod playback;
pub mod reader;
