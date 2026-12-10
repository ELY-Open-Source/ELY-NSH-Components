//! 1862 PostCard: generated from compose; renders and answers its checks.

use ely_social::{post_card};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(post_card().author("Mara").text("Ship it").counts(vec![12, 3, 1]).on_more(move || said.set("more".into())))))
}

#[test]
fn post_card_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("label:Post options").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:more").unwrap(), "missing {}; on screen: {:?}", "text:said:more", app.screen().texts());
}
