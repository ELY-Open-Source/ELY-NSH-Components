//! 2074 AmmoCounter: generated from compose; renders and answers its checks.

use ely_game::{ammo_counter};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(ammo_counter().loaded(7).capacity(30).reserve(90).on_reload(move || said.set("reload".into())))))
}

#[test]
fn ammo_counter_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/^90 /").unwrap(), "missing {}; on screen: {:?}", "text:/^90 /", app.screen().texts());
    app.press("label:Reload weapon").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:reload").unwrap(), "missing {}; on screen: {:?}", "text:said:reload", app.screen().texts());
}
