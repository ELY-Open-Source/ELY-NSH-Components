//! 2228 TaktBoard: generated from compose; renders and answers its checks.

use ely_industry::{takt_board};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(takt_board().takt(58).elapsed(40).plan(120).actual(116))))
}

#[test]
fn takt_board_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("label:/Takt remaining 18/").unwrap(), "missing {}; on screen: {:?}", "label:/Takt remaining 18/", app.screen().texts());
    assert!(app.screen().matches("text:-4").unwrap(), "missing {}; on screen: {:?}", "text:-4", app.screen().texts());
}
