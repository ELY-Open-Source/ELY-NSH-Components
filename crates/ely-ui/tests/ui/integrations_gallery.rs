//! 1125 IntegrationsGallery: generated from compose; renders and answers its checks.

use ely_saas::{integrations_gallery};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(900.0)).child(integrations_gallery().names(vec!["Slack".into(), "Stripe".into()]).categories(vec!["Chat".into(), "Payments".into()]).members(vec![0, 1]).connected(vec![1]).on_open(move |i: &u32| said.set(format!("open {i}").into())))))
}

#[test]
fn integrations_gallery_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:/^payments/i").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:/^stripe$/i").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:open 1").unwrap(), "missing {}; on screen: {:?}", "text:said:open 1", app.screen().texts());
}
