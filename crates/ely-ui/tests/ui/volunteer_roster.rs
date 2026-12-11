//! 2463 VolunteerRoster: generated from compose; renders and answers its checks.

use ely_gov::{volunteer_roster};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(volunteer_roster().names(vec!["Ada Wu".into(), "Ben Li".into()]).skills(vec!["First aid".into(), "Driver".into()]).hours(vec!["12".into(), "30".into()]).presence(vec![0, 2]))))
}

#[test]
fn volunteer_roster_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:/^Ben Li$/i").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:/^30$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^30$/i", app.screen().texts());
}
