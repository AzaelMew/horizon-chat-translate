// /chattr and /trans, before the server and Horizon's own commands see them.
// Signature unchanged in 26.4.1 (verified against client_and_screen_hooks.rs
// at commit 0632bb9: `fn native_command(&mut self, command: &str, ran: &mut bool)`).
fn translate_command(game: &mut crate::game::Game<'_>, command: &str, ran: &mut bool) {
    crate::game::chat_translate::command(game, command, ran);
}
