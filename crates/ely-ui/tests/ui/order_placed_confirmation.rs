//! 0644 OrderPlacedConfirmation: generated from compose; renders and answers its checks.

use ely_commerce::{order_placed_confirmation};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(order_placed_confirmation().order("NS-20418").email("ana@nord.example").arrives("APR 14").on_track(move || said.set("track".into()))))
}

#[test]
fn order_placed_confirmation_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:NS-20418").unwrap(), "missing {}; on screen: {:?}", "text:NS-20418", app.screen().texts());
    app.press("text:TRACK ORDER").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:track").unwrap(), "missing {}; on screen: {:?}", "text:said:track", app.screen().texts());
}
