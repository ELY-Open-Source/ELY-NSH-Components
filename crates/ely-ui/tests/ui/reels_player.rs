//! 1874 ReelsPlayer: generated from compose; renders and answers its checks.

use ely_social::{reels_player};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(reels_player().author("Theo").caption("Kickflip").counts(vec![10, 2, 1]).on_act(move |i: &u32| said.set(format!("act {i}").into())))))
}

#[test]
fn reels_player_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("label:Comment").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:act 1").unwrap(), "missing {}; on screen: {:?}", "text:said:act 1", app.screen().texts());
}
