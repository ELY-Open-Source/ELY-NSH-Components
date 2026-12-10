//! 2205 AssetDetail: generated from compose; renders and answers its checks.

use ely_industry::{asset_detail};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(asset_detail().name("Feed pump").tag("P-101A").terms(vec!["Make".into()]).details(vec!["Grundfos".into()]).on_action(move |i: &u32| said.set(format!("act {i}").into())))))
}

#[test]
fn asset_detail_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:Grundfos").unwrap(), "missing {}; on screen: {:?}", "text:Grundfos", app.screen().texts());
    app.press("text:SCHEDULE PM").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:act 1").unwrap(), "missing {}; on screen: {:?}", "text:said:act 1", app.screen().texts());
}
