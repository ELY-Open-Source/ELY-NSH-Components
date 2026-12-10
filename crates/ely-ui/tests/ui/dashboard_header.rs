//! 1064 DashboardHeader: generated from compose; renders and answers its checks.

use ely_saas::{dashboard_header};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(dashboard_header().title("Revenue").path(vec!["Home".into(), "Reports".into()]).updated("09:40").on_share(move || said.set("share".into()))))
}

#[test]
fn dashboard_header_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:SHARE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:share").unwrap(), "missing {}; on screen: {:?}", "text:said:share", app.screen().texts());
}
