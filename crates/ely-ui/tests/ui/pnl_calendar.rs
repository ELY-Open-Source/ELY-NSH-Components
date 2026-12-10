//! 0402 PnlCalendar: generated from compose; renders and answers its checks.

use ely_finance::{pnl_calendar};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(pnl_calendar().months(vec!["MAY".into(), "JUN".into()]).days(vec![vec![1.0; 5], vec![-1.0; 5]]).totals(vec!["+5".into(), "-5".into()]).on_month(move |m: &u32| said.set(format!("month {m}").into()))))
}

#[test]
fn pnl_calendar_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:MAY").unwrap(), "missing {}; on screen: {:?}", "text:MAY", app.screen().texts());
    app.press("label:Next month").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:month 1").unwrap(), "missing {}; on screen: {:?}", "text:said:month 1", app.screen().texts());
    assert!(app.screen().matches("text:JUN").unwrap(), "missing {}; on screen: {:?}", "text:JUN", app.screen().texts());
}
