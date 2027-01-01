// Finished translations reach the chat on the game thread, once a tick.
//
// 26.4.1: the old per-tick hook split into client_tick_pre / client_tick_post.
// We use _pre so the pending results are handed over before the frame renders.
fn translate_tick(game: &mut crate::game::Game<'_>) {
    crate::game::chat_translate::tick(game);
}
