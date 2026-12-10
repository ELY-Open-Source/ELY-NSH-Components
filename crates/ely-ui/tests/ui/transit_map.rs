//! 1752 TransitMap: generated from compose; renders and answers its checks.

use ely_travel::{transit_map};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(transit_map().lines(vec!["Red".into(), "Blue".into()]).on_line(move |i: &u32| said.set(format!("line {i}").into())))))
}

#[test]
fn transit_map_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:/blue/i").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:line 1").unwrap(), "missing {}; on screen: {:?}", "text:said:line 1", app.screen().texts());
}
