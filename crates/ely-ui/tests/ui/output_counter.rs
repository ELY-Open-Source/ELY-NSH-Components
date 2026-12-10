//! 2226 OutputCounter: generated from compose; renders and answers its checks.

use ely_industry::{output_counter};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(output_counter().count(612).target(800).rate(76.0))))
}

#[test]
fn output_counter_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("label:/Units produced/").unwrap(), "missing {}; on screen: {:?}", "label:/Units produced/", app.screen().texts());
    assert!(app.screen().matches("text:/800/").unwrap(), "missing {}; on screen: {:?}", "text:/800/", app.screen().texts());
    assert!(app.screen().matches("text:/76/").unwrap(), "missing {}; on screen: {:?}", "text:/76/", app.screen().texts());
}
