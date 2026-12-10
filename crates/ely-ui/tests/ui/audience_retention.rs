//! 2023 AudienceRetention: generated from compose; renders and answers its checks.

use ely_media::{audience_retention};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(audience_retention().average("4:12").ticks(vec!["0:00".into()]).retention(vec![100.0]).usual(vec![100.0]))))
}

#[test]
fn audience_retention_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/4:12/").unwrap(), "missing {}; on screen: {:?}", "text:/4:12/", app.screen().texts());
}
