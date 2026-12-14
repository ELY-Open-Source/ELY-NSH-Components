//! 1885 ProfileTabs: generated from compose; renders and answers its checks.

use ely_nsh_social::{profile_tabs};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(profile_tabs().tabs(vec!["Posts".into(), "Likes".into()]).counts(vec![4, 9]).on_change(move |i: &u32| said.set(format!("tab {i}").into())))))
}

#[test]
fn profile_tabs_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:LIKES 9").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:tab 1").unwrap(), "missing {}; on screen: {:?}", "text:said:tab 1", app.screen().texts());
}
