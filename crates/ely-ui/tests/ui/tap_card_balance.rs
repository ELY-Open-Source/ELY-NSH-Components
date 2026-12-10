//! 1758 TapCardBalance: generated from compose; renders and answers its checks.

use ely_travel::{tap_card_balance};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(tap_card_balance().balance(3.2).on_top_up(move |i: &u32| said.set(format!("top {i}").into())))))
}

#[test]
fn tap_card_balance_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:£50").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:top 2").unwrap(), "missing {}; on screen: {:?}", "text:said:top 2", app.screen().texts());
}
