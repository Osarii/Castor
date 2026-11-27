//! Red y navegación acotadas del futuro navegador de Quimera.
//!
//! Este crate no enlaza el host de Quimera ni crea UI. Cada URL, incluido cada
//! redirect, pasa por la política antes de abrir una conexión.

pub mod basic_page;
pub mod content_worker;
pub mod dom;
pub mod extraction;
pub mod forms;
pub mod images;
#[cfg(feature = "javascript")]
pub mod javascript;
pub mod layout;
pub mod navigation;
pub mod network;
pub mod privacy;
pub mod privacy_store;
pub mod site_storage;
pub mod style;
pub mod subresources;
pub mod tabs;
