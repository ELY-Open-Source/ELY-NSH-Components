//! 2141 MvpCard: generated from compose; renders and answers its checks.

use ely_game::{mvp_card};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(mvp_card().name("Ana").hero("Vex").feat("Damage").value(4210.0).on_commend(move || said.set("commend".into())))))
}

#[test]
fn mvp_card_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:COMMEND").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:commend").unwrap(), "missing {}; on screen: {:?}", "text:said:commend", app.screen().texts());
    assert!(app.screen().matches("text:COMMENDED").unwrap(), "missing {}; on screen: {:?}", "text:COMMENDED", app.screen().texts());
}
