//! 1182 BuildStatusBadge: generated from compose; renders and answers its checks.

use ely_devtools::{build_status_badge};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(build_status_badge().workflow("ci").run(42).state(2).on_open(move || said.set("open".into()))))
}

#[test]
fn build_status_badge_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:PASSED").unwrap(), "missing {}; on screen: {:?}", "text:PASSED", app.screen().texts());
    app.press("text:Open build log").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:open").unwrap(), "missing {}; on screen: {:?}", "text:said:open", app.screen().texts());
}
