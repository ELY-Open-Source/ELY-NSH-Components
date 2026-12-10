//! 1300 BusRouting: generated from compose; renders and answers its checks.

use ely_audio::{bus_routing};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(bus_routing().tracks(vec!["Kick".into(), "Snare".into()]).buses(vec!["Drums".into()]).patches(vec![0, 0, 1, 0]))))
}

#[test]
fn bus_routing_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/2/").unwrap(), "missing {}; on screen: {:?}", "text:/2/", app.screen().texts());
}
