fn chat_draw(
    game: &mut Game<'_>,
    batch: &mut HudBatch,
    now: f32,
    focused: bool,
    offset: [f32; 2],
) -> ::core::ops::ControlFlow<()> {
    let settings = crate::game::umbx_chat_heads::settings(game);
    if !settings.enabled {
        return ::core::ops::ControlFlow::Continue(());
    }
    crate::game::umbx_chat_heads::draw(game, batch, now, focused, offset, settings);
    ::core::ops::ControlFlow::Break(())
}
