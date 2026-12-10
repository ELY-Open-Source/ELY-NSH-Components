//! 2277 FireSystemPanel: generated from compose; renders and answers its checks.

use ely_industry::{fire_system_panel};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(fire_system_panel().zones(vec!["Z1 Store".into(), "Z2 Office".into()]).fire(vec![0]).events(vec!["FIRE Z1".into(), "10:42".into()]).on_key(move |i: &u32| said.set(format!("key {i}").into())))))
}

#[test]
fn fire_system_panel_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("label:/Z1 Store Fire/").unwrap(), "missing {}; on screen: {:?}", "label:/Z1 Store Fire/", app.screen().texts());
    app.press("text:SILENCE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:key 0").unwrap(), "missing {}; on screen: {:?}", "text:said:key 0", app.screen().texts());
}
