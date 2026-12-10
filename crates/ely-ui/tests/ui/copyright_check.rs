//! 2030 CopyrightCheck: generated from compose; renders and answers its checks.

use ely_media::{copyright_check};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(copyright_check().scanned(1.0).claims(vec!["Tide song".into()]).owners(vec!["Wave Rec".into()]).spans(vec!["0:10-0:40".into()]).on_dispute(move |i: &u32| said.set(format!("dispute {i}").into())))))
}

#[test]
fn copyright_check_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:DISPUTE CLAIM").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:dispute 0").unwrap(), "missing {}; on screen: {:?}", "text:said:dispute 0", app.screen().texts());
}
