//! 1105 UpgradeDialog: generated from compose; renders and answers its checks.

use ely_saas::{upgrade_dialog};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(upgrade_dialog().open(true).plans(vec!["Business".into(), "Enterprise".into()]).prices(vec!["USD 30".into(), "USD 60".into()]).today(vec!["USD 12.40".into(), "USD 31.00".into()]).on_upgrade(move |i: &u32| said.set(format!("up {i}").into()))))
}

#[test]
fn upgrade_dialog_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:ENTERPRISE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:USD 31.00").unwrap(), "missing {}; on screen: {:?}", "text:USD 31.00", app.screen().texts());
    app.press("text:CONFIRM UPGRADE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:up 1").unwrap(), "missing {}; on screen: {:?}", "text:said:up 1", app.screen().texts());
}
