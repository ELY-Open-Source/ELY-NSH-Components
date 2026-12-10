//! 1810 PlaceCard: generated from compose; renders and answers its checks.

use ely_travel::{place_card};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(place_card().name("Fábrica Coffee").open(true).on_directions(move || said.set("go".into())))))
}

#[test]
fn place_card_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:OPEN").unwrap(), "missing {}; on screen: {:?}", "text:OPEN", app.screen().texts());
    app.press("text:DIRECTIONS").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:go").unwrap(), "missing {}; on screen: {:?}", "text:said:go", app.screen().texts());
}
