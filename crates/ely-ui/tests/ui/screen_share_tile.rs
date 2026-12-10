//! 1929 ScreenShareTile: generated from compose; renders and answers its checks.

use ely_social::{screen_share_tile};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(screen_share_tile().name("Theo").on_expand(move || said.set("expand".into())))))
}

#[test]
fn screen_share_tile_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("label:Expand screen share").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:expand").unwrap(), "missing {}; on screen: {:?}", "text:said:expand", app.screen().texts());
}
