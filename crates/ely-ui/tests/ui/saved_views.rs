//! 1076 SavedViews: generated from compose; renders and answers its checks.

use ely_saas::{saved_views};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(saved_views().names(vec!["Q4 pipeline".into(), "Churned".into()]).owners(vec!["Ana".into(), "Ben".into()]).on_open(move |i: &u32| said.set(format!("open {i}").into()))))
}

#[test]
fn saved_views_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:CHURNED · BEN").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:open 1").unwrap(), "missing {}; on screen: {:?}", "text:said:open 1", app.screen().texts());
}
