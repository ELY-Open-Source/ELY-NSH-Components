//! 1895 ProfileVisitors: generated from compose; renders and answers its checks.

use ely_social::{profile_visitors};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(profile_visitors().visits("48").names(vec!["Theo".into()]).times(vec!["2 h".into()]).on_select(move |i: &u32| said.set(format!("visitor {i}").into())))))
}

#[test]
fn profile_visitors_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:THEO").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:visitor 0").unwrap(), "missing {}; on screen: {:?}", "text:said:visitor 0", app.screen().texts());
}
