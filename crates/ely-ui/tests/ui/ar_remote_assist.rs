//! 2222 ArRemoteAssist: generated from compose; renders and answers its checks.

use ely_industry::{ar_remote_assist};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(ar_remote_assist().expert("Lena Vogt").on_end(move || said.set("end".into())))))
}

#[test]
fn ar_remote_assist_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/Lena Vogt/").unwrap(), "missing {}; on screen: {:?}", "text:/Lena Vogt/", app.screen().texts());
    app.press("label:End").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:end").unwrap(), "missing {}; on screen: {:?}", "text:said:end", app.screen().texts());
}
