//! 2059 HomepageCurator: generated from compose; renders and answers its checks.

use ely_media::{homepage_curator};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(homepage_curator().stories(vec!["A".into(), "B".into()]).slots(vec!["Lead".into(), "Second".into()]).on_reorder(move |o: &Vec<u32>| said.set(format!("order {o:?}").into())))))
}

#[test]
fn homepage_curator_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("label:Move story down >> nth=0").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:order [1, 0]").unwrap(), "missing {}; on screen: {:?}", "text:said:order [1, 0]", app.screen().texts());
}
