//! 0929 CaregiverShare: generated from compose; renders and answers its checks.

use ely_medical::{caregiver_share};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(caregiver_share().caregivers(vec!["Kari Nordmann".into()]).roles(vec!["Daughter".into()]).on_revoke(move |i: &u32| said.set(format!("revoke {i}").into()))))
}

#[test]
fn caregiver_share_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:KARI NORDMANN").unwrap(), "missing {}; on screen: {:?}", "text:KARI NORDMANN", app.screen().texts());
    app.press("text:REVOKE").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:REVOKE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:revoke 0").unwrap(), "missing {}; on screen: {:?}", "text:said:revoke 0", app.screen().texts());
}
