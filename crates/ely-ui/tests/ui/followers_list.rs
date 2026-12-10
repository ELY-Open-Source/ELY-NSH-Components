//! 1896 FollowersList: generated from compose; renders and answers its checks.

use ely_social::{followers_list};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(followers_list().names(vec!["Theo".into()]).handles(vec!["@theo".into()]).on_follow(move |i: &u32| said.set(format!("follow {i}").into())))))
}

#[test]
fn followers_list_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:FOLLOW BACK").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:follow 0").unwrap(), "missing {}; on screen: {:?}", "text:said:follow 0", app.screen().texts());
}
