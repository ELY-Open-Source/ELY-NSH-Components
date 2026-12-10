//! 1650 MapLayerToggle: generated from compose; renders and answers its checks.

use ely_car::{map_layer_toggle};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(map_layer_toggle().on_change(move |v: &Vec<String>| said.set(format!("layers {}", v.len()).into())))))
}

#[test]
fn map_layer_toggle_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:TRAFFIC").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:layers 1").unwrap(), "missing {}; on screen: {:?}", "text:said:layers 1", app.screen().texts());
}
