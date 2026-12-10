//! 0594 SizeGuide: generated from compose; renders and answers its checks.

use ely_commerce::{size_guide};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(size_guide().sizes(vec!["S".into(), "M".into()]).measures(vec!["CHEST".into()]).values(vec![vec![90.0], vec![96.0]])))
}

#[test]
fn size_guide_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:SIZE GUIDE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:96").unwrap(), "missing {}; on screen: {:?}", "text:96", app.screen().texts());
    app.press("text:IN").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:37.8").unwrap(), "missing {}; on screen: {:?}", "text:37.8", app.screen().texts());
}
