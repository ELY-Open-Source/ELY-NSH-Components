//! 2067 RightsLicensing: generated from compose; renders and answers its checks.

use ely_media::{rights_licensing};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(rights_licensing().asset("Harbour").days(12).on_renew(move || said.set("renew".into())))))
}

#[test]
fn rights_licensing_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:LICENCE EXPIRING").unwrap(), "missing {}; on screen: {:?}", "text:LICENCE EXPIRING", app.screen().texts());
    app.press("text:RENEW LICENCE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:renew").unwrap(), "missing {}; on screen: {:?}", "text:said:renew", app.screen().texts());
}
