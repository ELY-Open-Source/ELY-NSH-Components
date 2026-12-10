//! 1888 MutualFriends: generated from compose; renders and answers its checks.

use ely_social::{mutual_friends};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(mutual_friends().names(vec!["Theo".into(), "Ines".into(), "Ola".into()]).on_open(move || said.set("open".into())))))
}

#[test]
fn mutual_friends_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:SEE ALL").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:open").unwrap(), "missing {}; on screen: {:?}", "text:said:open", app.screen().texts());
}
