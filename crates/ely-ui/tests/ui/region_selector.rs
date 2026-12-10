//! 1248 RegionSelector: generated from compose; renders and answers its checks.

use ely_devtools::{region_selector};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(region_selector().continents(vec!["Europe".into(), "Asia".into()]).regions(vec!["eu-west-1".into(), "ap-east-1".into()]).owners(vec![0, 1]).latencies(vec![24.0, 180.0]).on_change(move |r: &String| said.set(format!("region {r}").into())))))
}

#[test]
fn region_selector_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:ASIA").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:/ap-east-1/i").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:region ap-east-1").unwrap(), "missing {}; on screen: {:?}", "text:said:region ap-east-1", app.screen().texts());
}
