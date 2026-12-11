//! 2391 VppEnrollment: generated from compose; renders and answers its checks.

use ely_energy::{vpp_enrollment};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(vpp_enrollment().devices(vec!["Home battery".into()]).on_join(move |v: &Vec<String>| said.set(format!("join {}", v.len()).into())))))
}

#[test]
fn vpp_enrollment_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("label:/^Home battery$/i").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("label:Allow grid dispatch").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:ENROLL IN VPP").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:join 1").unwrap(), "missing {}; on screen: {:?}", "text:said:join 1", app.screen().texts());
}
