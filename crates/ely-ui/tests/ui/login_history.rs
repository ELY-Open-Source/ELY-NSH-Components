//! 0580 LoginHistory: generated from compose; renders and answers its checks.

use ely_banking::{login_history};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(login_history().devices(vec!["IPHONE".into()]).events(vec!["SIGNED IN".into()]).times(vec!["09:12".into()]).on_secure(move || said.set("secure".into()))))
}

#[test]
fn login_history_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:09:12").unwrap(), "missing {}; on screen: {:?}", "text:09:12", app.screen().texts());
    app.press("text:SECURE ACCOUNT").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:secure").unwrap(), "missing {}; on screen: {:?}", "text:said:secure", app.screen().texts());
}
