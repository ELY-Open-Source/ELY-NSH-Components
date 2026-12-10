//! 2091 MainMenu: generated from compose; renders and answers its checks.

use ely_game::{main_menu};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(main_menu().saved(true).on_pick(move |i: &u32| said.set(format!("pick {i}").into())))))
}

#[test]
fn main_menu_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:SETTINGS").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:pick 3").unwrap(), "missing {}; on screen: {:?}", "text:said:pick 3", app.screen().texts());
}
