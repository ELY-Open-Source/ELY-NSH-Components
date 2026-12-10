//! 0685 SalesOverviewChart: generated from compose; renders and answers its checks.

use ely_commerce::{sales_overview_chart};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(sales_overview_chart().current(vec![1.0, 2.0]).previous(vec![1.0, 1.5]).ticks(vec!["MON".into(), "TUE".into()]).on_range(move |i: &u32| said.set(format!("range {i}").into()))))
}

#[test]
fn sales_overview_chart_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:90D").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:range 2").unwrap(), "missing {}; on screen: {:?}", "text:said:range 2", app.screen().texts());
}
