//! 2204 AssetRegistry: generated from compose; renders and answers its checks.

use ely_industry::{asset_registry};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(asset_registry().rows(vec![vec!["P-101A".into(), "Feed pump".into(), "Area 2".into(), "Running".into()]]).on_open(move |i: &u32| said.set(format!("open {i}").into())))))
}

#[test]
fn asset_registry_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:P-101A").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:open 0").unwrap(), "missing {}; on screen: {:?}", "text:said:open 0", app.screen().texts());
}
