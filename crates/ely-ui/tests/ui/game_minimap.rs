//! 2076 GameMinimap: generated from compose; renders and answers its checks.

use ely_game::{game_minimap};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(game_minimap().zoom(1).on_zoom(move |z: &u32| said.set(format!("zoom {z}").into())))))
}

#[test]
fn game_minimap_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("label:Zoom in minimap").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:zoom 2").unwrap(), "missing {}; on screen: {:?}", "text:said:zoom 2", app.screen().texts());
}
