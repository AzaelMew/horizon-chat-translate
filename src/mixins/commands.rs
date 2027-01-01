// So the chat box completes and colours the mod's commands.
//
// 26.4.1 ADAPTATION PENDING: the old hook passed `Vec<&'static str>` usage
// strings; the new `native_register_client_commands` hands over
// `Vec<mod_api::Command>`. The Command constructor's fields (usage, operator
// level, …) must be confirmed against the SDK on the first
// `cargo horizon-mod check` — the compiler will name them.
fn translate_commands(commands: &mut Vec<mod_api::Command>) {
    crate::game::chat_translate::commands_usages(commands);
}
