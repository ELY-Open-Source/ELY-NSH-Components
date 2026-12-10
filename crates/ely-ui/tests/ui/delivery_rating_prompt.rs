//! 0664 DeliveryRatingPrompt: generated from compose; renders and answers its checks.

use ely_commerce::{delivery_rating_prompt};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(delivery_rating_prompt().courier("JONAS")))
}

#[test]
fn delivery_rating_prompt_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:ON TIME").unwrap(), "missing {}; on screen: {:?}", "text:ON TIME", app.screen().texts());
}
