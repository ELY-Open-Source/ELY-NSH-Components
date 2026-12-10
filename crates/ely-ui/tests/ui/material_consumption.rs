//! 2232 MaterialConsumption: generated from compose; renders and answers its checks.

use ely_industry::{material_consumption};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(material_consumption().materials(vec!["Steel".into()]).planned(vec![10.0]).used(vec![10.6]).unit("t"))))
}

#[test]
fn material_consumption_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:Steel >> nth=1").unwrap(), "missing {}; on screen: {:?}", "text:Steel >> nth=1", app.screen().texts());
    assert!(app.screen().matches("text:+0.6").unwrap(), "missing {}; on screen: {:?}", "text:+0.6", app.screen().texts());
}
