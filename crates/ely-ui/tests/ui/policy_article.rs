//! 2426 PolicyArticle: generated from compose; renders and answers its checks.

use ely_gov::{policy_article};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(policy_article().title("Rent subsidy rules").number("No. 14").headings(vec!["Scope".into(), "Amounts".into()]).sections(vec!["Who it covers.".into(), "Up to 800 a month.".into()]))))
}

#[test]
fn policy_article_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/^Who it covers.$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^Who it covers.$/i", app.screen().texts());
    app.press("text:/^Amounts$/i").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:/^Up to 800 a month.$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^Up to 800 a month.$/i", app.screen().texts());
}
