//! 1081 GeoDistribution: generated from compose; renders and answers its checks.

use ely_saas::{geo_distribution};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(geo_distribution().regions(vec!["Norway".into(), "Japan".into()]).values(vec![40.0, 90.0]).unit("users").on_select(move |i: &u32| said.set(format!("region {i}").into()))))
}

#[test]
fn geo_distribution_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:TABLE").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:Japan").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:region 1").unwrap(), "missing {}; on screen: {:?}", "text:said:region 1", app.screen().texts());
}
