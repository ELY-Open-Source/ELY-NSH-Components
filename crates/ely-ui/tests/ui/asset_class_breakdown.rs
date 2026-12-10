//! 0408 AssetClassBreakdown: generated from compose; renders and answers its checks.

use ely_finance::{asset_class_breakdown};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(asset_class_breakdown().classes(vec!["EQUITY".into()]).actual(vec![62.0]).target(vec![60.0])))
}

#[test]
fn asset_class_breakdown_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:+2.0").unwrap(), "missing {}; on screen: {:?}", "text:+2.0", app.screen().texts());
}
