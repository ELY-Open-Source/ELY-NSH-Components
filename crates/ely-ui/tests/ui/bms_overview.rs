//! 2337 BmsOverview: generated from compose; renders and answers its checks.

use ely_energy::{bms_overview};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(bms_overview().soc(0.62).readings(vec!["812 V".into()]).warnings(vec!["Rack 4 cell delta high".into()]))))
}

#[test]
fn bms_overview_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:812 V").unwrap(), "missing {}; on screen: {:?}", "text:812 V", app.screen().texts());
    assert!(app.screen().matches("text:/^Rack 4 cell delta high$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^Rack 4 cell delta high$/i", app.screen().texts());
}
