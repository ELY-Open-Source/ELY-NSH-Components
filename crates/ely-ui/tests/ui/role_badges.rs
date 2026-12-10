//! 1906 RoleBadges: generated from compose; renders and answers its checks.

use ely_social::{role_badges};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(role_badges().roles(vec!["Admin".into()]).on_remove(move |i: &u32| said.set(format!("remove {i}").into())))))
}

#[test]
fn role_badges_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("label:/^Remove /i").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:remove 0").unwrap(), "missing {}; on screen: {:?}", "text:said:remove 0", app.screen().texts());
}
