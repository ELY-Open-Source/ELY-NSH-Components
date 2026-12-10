//! 1634 MapView: generated from compose; renders and answers its checks.

use ely_car::{map_view};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(map_view().rows(vec!["N".into()]).columns(vec!["W".into(), "E".into()]).traffic(vec![vec![0.2, 0.8]]).on_orient(move |i: &u32| said.set(format!("orient {i}").into())))))
}

#[test]
fn map_view_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:HEADING UP").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:orient 1").unwrap(), "missing {}; on screen: {:?}", "text:said:orient 1", app.screen().texts());
}
