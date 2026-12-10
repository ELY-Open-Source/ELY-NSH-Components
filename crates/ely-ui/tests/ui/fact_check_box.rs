//! 1972 FactCheckBox: generated from compose; renders and answers its checks.

use ely_media::{fact_check_box};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(fact_check_box().claim("Rain fell").verdict(2).sources(vec!["Met office".into()]).on_source(move |i: &u32| said.set(format!("source {i}").into())))))
}

#[test]
fn fact_check_box_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:MET OFFICE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:source 0").unwrap(), "missing {}; on screen: {:?}", "text:said:source 0", app.screen().texts());
}
