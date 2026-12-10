//! 1720 DriverProfiles: generated from compose; renders and answers its checks.

use ely_car::{driver_profiles};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(driver_profiles().names(vec!["Alex".into(), "Jo".into()]).values(vec!["1".into()]))))
}

#[test]
fn driver_profiles_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:ALEX").unwrap(), "missing {}; on screen: {:?}", "text:ALEX", app.screen().texts());
}
