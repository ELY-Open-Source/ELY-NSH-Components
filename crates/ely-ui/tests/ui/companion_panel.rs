//! 2127 CompanionPanel: generated from compose; renders and answers its checks.

use ely_game::{CompanionPanelEvent, companion_panel};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(companion_panel().names(vec!["Oda".into()]).on_order(move |e: &CompanionPanelEvent| if let CompanionPanelEvent::Order(i, o) = e { said.set(format!("order {i} {o}").into()) }))))
}

#[test]
fn companion_panel_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:AGGRESSIVE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:order 0 2").unwrap(), "missing {}; on screen: {:?}", "text:said:order 0 2", app.screen().texts());
}
