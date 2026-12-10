//! 2197 StationCard: generated from compose; renders and answers its checks.

use ely_industry::{station_card};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(station_card().name("Weld 2").operator("R. Ortiz").parts(214).cycle(40.0).running(true).on_open(move || said.set("open".into())))))
}

#[test]
fn station_card_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/Weld 2/i").unwrap(), "missing {}; on screen: {:?}", "text:/Weld 2/i", app.screen().texts());
    app.press("text:INSPECT").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:open").unwrap(), "missing {}; on screen: {:?}", "text:said:open", app.screen().texts());
}
