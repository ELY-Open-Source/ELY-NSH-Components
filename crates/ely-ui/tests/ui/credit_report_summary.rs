//! 0556 CreditReportSummary: generated from compose; renders and answers its checks.

use ely_banking::{credit_report_summary};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(credit_report_summary().figures(vec!["7".into(), "18%".into()])))
}

#[test]
fn credit_report_summary_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:18%").unwrap(), "missing {}; on screen: {:?}", "text:18%", app.screen().texts());
}
