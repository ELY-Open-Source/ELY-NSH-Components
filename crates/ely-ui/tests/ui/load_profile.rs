//! 2289 LoadProfile: generated from compose; renders and answers its checks.

use ely_industry::{load_profile};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(load_profile().days(vec!["Mon".into()]).hours(vec!["08".into(), "09".into()]).values(vec![vec![620.0, 910.0]]).peak("Tue 14:00, 1 340 kW"))))
}

#[test]
fn load_profile_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/Tue 14:00/").unwrap(), "missing {}; on screen: {:?}", "text:/Tue 14:00/", app.screen().texts());
}
