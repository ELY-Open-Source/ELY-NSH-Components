//! 2421 DigitalIdCard: generated from compose; renders and answers its checks.

use ely_gov::{digital_id_card};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(digital_id_card().name("Lin Qiao").kind("Resident card").details(vec!["440106 1990 0312".into()]).code("ID:440106").on_show(move || said.set("show".into())))))
}

#[test]
fn digital_id_card_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/^440106 1990 0312$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^440106 1990 0312$/i", app.screen().texts());
    app.press("text:SHOW FULL CODE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:show").unwrap(), "missing {}; on screen: {:?}", "text:said:show", app.screen().texts());
}
