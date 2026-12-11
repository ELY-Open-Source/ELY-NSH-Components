//! 2412 HseDashboard: generated from compose; renders and answers its checks.

use ely_energy::{hse_dashboard};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(hse_dashboard().days(214).actions(vec!["Replace guard on P-104".into()]).on_open(move |i: &u32| said.set(format!("open {i}").into())))))
}

#[test]
fn hse_dashboard_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:/^Replace guard on P-104$/i").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:open 0").unwrap(), "missing {}; on screen: {:?}", "text:said:open 0", app.screen().texts());
}
