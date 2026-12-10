//! 2250 FirstArticle: generated from compose; renders and answers its checks.

use ely_industry::{first_article};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(first_article().part("Bracket B-12").drawing("DWG-12 Rev C").rows(vec![vec!["1".into(), "120 ± 0.2".into(), "120.05".into(), "OK".into()]]).on_reject(move || said.set("reject".into())))))
}

#[test]
fn first_article_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:120.05").unwrap(), "missing {}; on screen: {:?}", "text:120.05", app.screen().texts());
    app.press("text:REJECT").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:reject").unwrap(), "missing {}; on screen: {:?}", "text:said:reject", app.screen().texts());
}
