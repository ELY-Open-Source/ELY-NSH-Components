//! 1730 DestinationSheet: generated from compose; renders and answers its checks.

use ely_travel::{destination_sheet};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(destination_sheet().open(true).places(vec!["Harbour Road".into()]).on_pick(move |i: &u32| said.set(format!("pick {i}").into())))))
}

#[test]
fn destination_sheet_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:/harbour road/i").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:pick 0").unwrap(), "missing {}; on screen: {:?}", "text:said:pick 0", app.screen().texts());
}
