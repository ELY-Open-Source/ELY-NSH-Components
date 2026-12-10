//! 2113 RarityFrame: generated from compose; renders and answers its checks.

use ely_game::{rarity_frame};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(rarity_frame().name("Ashblade").rarity(4))))
}

#[test]
fn rarity_frame_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:LEGENDARY").unwrap(), "missing {}; on screen: {:?}", "text:LEGENDARY", app.screen().texts());
    assert!(app.screen().matches("text:Ashblade").unwrap(), "missing {}; on screen: {:?}", "text:Ashblade", app.screen().texts());
}
