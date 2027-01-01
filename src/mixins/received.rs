// Adds the [t] button at the end of the chat line.
//
// 26.4.1 ADAPTATION PENDING: the hook now hands over a single
// `mod_api::__private::ClientChatReceivedCall` instead of the 26.3
// `(overlay: bool, line: &mut Text)` pair. The exact field names of the
// generated Call struct must be confirmed on the first
// `cargo horizon-mod check` against the pinned SDK — the compiler error will
// name the real fields. The two candidates below mirror the 26.3 arguments.
fn translate_received(call: mod_api::__private::ClientChatReceivedCall<'_>) {
    // If the struct keeps its fields public and 26.3-shaped this compiles as
    // written; otherwise rename per the compiler's field list.
    crate::game::chat_translate::received(call.overlay, &mut call.line);
}
