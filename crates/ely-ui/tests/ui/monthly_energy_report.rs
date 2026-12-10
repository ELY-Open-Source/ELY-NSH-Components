//! 1576 MonthlyEnergyReport: generated from compose; renders and answers its checks.

use ely_home::{monthly_energy_report};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(monthly_energy_report().month("November 2026").on_download(move || said.set("dl".into())))))
}

#[test]
fn monthly_energy_report_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:DOWNLOAD PDF").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:dl").unwrap(), "missing {}; on screen: {:?}", "text:said:dl", app.screen().texts());
}
