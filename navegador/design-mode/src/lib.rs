//! Design Mode operates on Lodge's actual document and layout, never a second DOM.
pub mod browser;
pub mod captures;
pub mod history;
pub mod inspection;
pub mod policy;
pub mod source;
pub mod store;

pub mod development;
pub mod edicion;

pub mod context;

pub mod protections;

#[path = "../../process_group.rs"]
pub mod process_group;

pub mod static_server;
