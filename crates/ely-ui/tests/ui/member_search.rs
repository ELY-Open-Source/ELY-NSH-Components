//! 1917 MemberSearch: generated from compose; renders and answers its checks.

use ely_social::{member_search};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(member_search().names(vec!["Ola".into(), "Ines".into()]).roles(vec!["Member".into(), "Admin".into()]).on_select(move |i: &u32| said.set(format!("member {i}").into())))))
}

#[test]
fn member_search_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:INES").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:member 1").unwrap(), "missing {}; on screen: {:?}", "text:said:member 1", app.screen().texts());
}
