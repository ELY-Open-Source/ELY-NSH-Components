//! 2274 MusterStatus: generated from compose; renders and answers its checks.

use ely_industry::{muster_status};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(muster_status().total(150).safe(147).missing(vec!["J. Park".into()]).on_found(move |i: &u32| said.set(format!("found {i}").into())))))
}

#[test]
fn muster_status_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:/^J\\. Park$/i").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:found 0").unwrap(), "missing {}; on screen: {:?}", "text:said:found 0", app.screen().texts());
}
