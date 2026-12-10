//! 0643 CrossSellRow: generated from compose; renders and answers its checks.

use ely_commerce::{cross_sell_row};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(cross_sell_row().names(vec!["BULB".into()]).prices(vec!["$6".into()]).on_add(move |i: &u32| said.set(format!("add {i}").into()))))
}

#[test]
fn cross_sell_row_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:$6").unwrap(), "missing {}; on screen: {:?}", "text:$6", app.screen().texts());
}
