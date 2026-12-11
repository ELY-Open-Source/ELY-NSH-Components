//! 2459 EarthquakeFeed: generated from compose; renders and answers its checks.

use ely_gov::{earthquake_feed};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(earthquake_feed().places(vec!["Coast 40 km E".into()]).magnitudes(vec![4.6]).depths(vec![10.0]).times(vec!["09:41".into()]).on_safety(move || said.set("safety".into())))))
}

#[test]
fn earthquake_feed_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/^Coast 40 km E$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^Coast 40 km E$/i", app.screen().texts());
    app.press("text:SAFETY ADVICE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:safety").unwrap(), "missing {}; on screen: {:?}", "text:said:safety", app.screen().texts());
}
