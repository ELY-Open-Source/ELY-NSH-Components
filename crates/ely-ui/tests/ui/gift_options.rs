//! 0637 GiftOptions: generated from compose; renders and answers its checks.

use ely_commerce::{gift_options};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(gift_options().wraps(vec!["KRAFT".into(), "LINEN".into()]).max(200).on_change(move |v: &Vec<String>| said.set(format!("gift {}", v[0]).into()))))
}

#[test]
fn gift_options_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("label:This order is a gift").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:gift true").unwrap(), "missing {}; on screen: {:?}", "text:said:gift true", app.screen().texts());
    assert!(app.screen().matches("text:LINEN").unwrap(), "missing {}; on screen: {:?}", "text:LINEN", app.screen().texts());
}
