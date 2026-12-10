//! 2236 ScrapReporting: generated from compose; renders and answers its checks.

use ely_industry::{ScrapReportingEvent, scrap_reporting};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(scrap_reporting().order("WO-881").reasons(vec!["Burr".into(), "Crack".into()]).on_report(move |e: &ScrapReportingEvent| { let ScrapReportingEvent::Report(r, q) = e; said.set(format!("scrap {r} {q}").into()) }))))
}

#[test]
fn scrap_reporting_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:/^Crack$/i").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:LOG SCRAP").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:scrap 1 1").unwrap(), "missing {}; on screen: {:?}", "text:said:scrap 1 1", app.screen().texts());
}
