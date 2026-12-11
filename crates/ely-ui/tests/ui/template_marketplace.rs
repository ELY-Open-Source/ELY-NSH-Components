//! 2617 TemplateMarketplace: generated from compose; renders and answers its checks.

use ely_ai::{template_marketplace};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(template_marketplace().categories(vec!["Sales".into()]).titles(vec!["Lead triage".into(), "Invoice chase".into()]).uses(vec!["".into(), "".into()]).pages(3).on_open(move |i: &u32| said.set(format!("open {i}").into())))))
}

#[test]
fn template_marketplace_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:/^Invoice chase$/i").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:open 1").unwrap(), "missing {}; on screen: {:?}", "text:said:open 1", app.screen().texts());
}
