//! 1818 StreetViewEntry: generated from compose; renders and answers its checks.

use ely_travel::{street_view_entry};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(street_view_entry().place("Rua Augusta 24").on_open(move || said.set("open".into())))))
}

#[test]
fn street_view_entry_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("label:/Open street view/i").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:open").unwrap(), "missing {}; on screen: {:?}", "text:said:open", app.screen().texts());
}
