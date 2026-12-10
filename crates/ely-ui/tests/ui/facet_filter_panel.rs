//! 0611 FacetFilterPanel: generated from compose; renders and answers its checks.

use ely_commerce::{facet_filter_panel};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(facet_filter_panel().groups(vec!["MATERIAL".into()]).options(vec!["OAK / STEEL".into()]).results(12).on_reset(move || said.set("reset".into()))))
}

#[test]
fn facet_filter_panel_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:RESET").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:reset").unwrap(), "missing {}; on screen: {:?}", "text:said:reset", app.screen().texts());
}
