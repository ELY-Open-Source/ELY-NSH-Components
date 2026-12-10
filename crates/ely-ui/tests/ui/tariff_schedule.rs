//! 1564 TariffSchedule: generated from compose; renders and answers its checks.

use ely_home::{tariff_schedule};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(tariff_schedule().rates(vec!["34p".into(), "24p".into(), "9p".into()]))))
}

#[test]
fn tariff_schedule_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/34p/").unwrap(), "missing {}; on screen: {:?}", "text:/34p/", app.screen().texts());
}
