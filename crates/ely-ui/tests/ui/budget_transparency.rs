//! 2522 BudgetTransparency: generated from compose; renders and answers its checks.

use ely_gov::{budget_transparency};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(budget_transparency().years(vec!["2025".into(), "2026".into()]).departments(vec!["Transport".into()]).budget(vec![820.0]).spent(vec![790.0]).on_year(move |i: &u32| said.set(format!("year {i}").into())))))
}

#[test]
fn budget_transparency_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/^Transport$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^Transport$/i", app.screen().texts());
    app.press("text:/^2026$/i").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:year 1").unwrap(), "missing {}; on screen: {:?}", "text:said:year 1", app.screen().texts());
}
