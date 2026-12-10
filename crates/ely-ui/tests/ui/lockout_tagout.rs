//! 2216 LockoutTagout: generated from compose; renders and answers its checks.

use ely_industry::{lockout_tagout};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(lockout_tagout().name("Mixer 2").points(vec!["Main breaker".into()]).owners(vec!["Ana Ruiz".into()]).locked(true).on_release(move || said.set("release".into())))))
}

#[test]
fn lockout_tagout_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:ISOLATED").unwrap(), "missing {}; on screen: {:?}", "text:ISOLATED", app.screen().texts());
    app.press("text:REMOVE LOCK").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:release").unwrap(), "missing {}; on screen: {:?}", "text:said:release", app.screen().texts());
}
