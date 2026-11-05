//! Desktop driving adapter (ADR-0002, ADR-0005): Tauri commands that call application use
//! cases and return serde DTOs. No business rules live here.
pub mod commands;
pub mod dto;
pub mod library;
pub mod ops;
pub mod ui_commands;
