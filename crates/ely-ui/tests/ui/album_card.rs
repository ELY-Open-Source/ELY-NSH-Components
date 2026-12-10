//! 1372 AlbumCard: generated from compose; renders and answers its checks.

use ely_audio::{album_card};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(album_card().title("Tidal").artist("Mira Vos").year(2024).tracks(11).on_play(move || said.set("play".into())))))
}

#[test]
fn album_card_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:PLAY ALBUM").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:play").unwrap(), "missing {}; on screen: {:?}", "text:said:play", app.screen().texts());
}
