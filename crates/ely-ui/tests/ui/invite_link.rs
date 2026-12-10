//! 1913 InviteLink: generated from compose; renders and answers its checks.

use ely_social::{invite_link};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(invite_link().link("ely.to/j/4KQ2").uses(3).on_expiry(move |i: &u32| said.set(format!("expiry {i}").into())))))
}

#[test]
fn invite_link_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:NEVER").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:expiry 2").unwrap(), "missing {}; on screen: {:?}", "text:said:expiry 2", app.screen().texts());
}
