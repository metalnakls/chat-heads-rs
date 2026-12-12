fn record_player(line: &horizon_client::text::Text, source: &horizon_client::chat::ChatSource) {
    if matches!(source, horizon_client::chat::ChatSource::Player) {
        ::chat_heads_rs::note_player(line.strip_legacy().plain());
    }
}
