//! 1739 TripShare: generated from compose; renders and answers its checks.

use ely_travel::{trip_share};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(trip_share().on_change(move |v: &bool| said.set(format!("share {v}").into())))))
}

#[test]
fn trip_share_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("label:/Share live trip/i").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:share true").unwrap(), "missing {}; on screen: {:?}", "text:said:share true", app.screen().texts());
}
