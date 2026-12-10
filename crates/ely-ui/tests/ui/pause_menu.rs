//! 2092 PauseMenu: generated from compose; renders and answers its checks.

use ely_game::{pause_menu};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(pause_menu().open(true).played("1:20").on_pick(move |i: &u32| said.set(format!("pick {i}").into())))))
}

#[test]
fn pause_menu_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:RESUME").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:pick 0").unwrap(), "missing {}; on screen: {:?}", "text:said:pick 0", app.screen().texts());
}
