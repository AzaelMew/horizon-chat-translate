//! Chat Translate — a Horizon native mod (.hmod, mixin bundle style).
//!
//! Everything functional lives in the two support modules declared in
//! `horizon-mod.toml`:
//!
//! * `src/runtime.rs` is injected into `crates/horizon-client/src/game.rs` as
//!   `crate::game::chat_translate`; it holds the state, the HTTP workers on a
//!   background thread, the commands and the `[t]` button logic.
//! * `src/chat_insert.rs` is injected into
//!   `crates/horizon-client-render/src/chat.rs` as
//!   `crate::translate_insert`; it inserts the translated line under the
//!   clicked one.
//!
//! `src/mixins/*.rs` are one-function helper files: the launcher's mixin
//! tool copies each into the target function's context (see
//! `horizon-mod.toml` for the 26.4.1 targets).
//!
//! The crate root itself carries no hooks: every entry point is a mixin, so
//! the `Hooks` impl stays empty and only marks the crate as a mod.

/// Crate identity echoed into the mixin helpers' telemetry.
pub const MOD_ID: &str = "chat_translate";
pub const MOD_VERSION: &str = env!("CARGO_PKG_VERSION");

#[mod_api::horizon_mod]
impl mod_api::Hooks for ChatTranslate {
    // No named hooks: all entry points are native mixins declared in
    // horizon-mod.toml. This impl exists because the mod API requires one
    // Hooks impl at the crate root.
}

/// Marker type for the single `Hooks` impl.
pub struct ChatTranslate;
