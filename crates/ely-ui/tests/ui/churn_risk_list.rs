//! 1155 ChurnRiskList: generated from compose; renders and answers its checks.

use ely_saas::{churn_risk_list};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(900.0)).child(churn_risk_list().accounts(vec!["Acme".into(), "Nord".into(), "Vik".into()]).revenue(vec![100.0, 200.0, 50.0]).risk(vec![60.0, 90.0, 10.0]).currency("USD").on_open(move |i: &u32| said.set(format!("open {i}").into())))))
}

#[test]
fn churn_risk_list_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(!app.screen().matches("text:Vik").unwrap(), "still shows {}; on screen: {:?}", "text:Vik", app.screen().texts());
    app.press("text:Nord").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:open 1").unwrap(), "missing {}; on screen: {:?}", "text:said:open 1", app.screen().texts());
}
