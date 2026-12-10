//! 1993 ParentalRating: generated from compose; renders and answers its checks.

use ely_media::{parental_rating};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(parental_rating().rating("PG-13").board("MPA").reasons(vec!["Peril".into()]))))
}

#[test]
fn parental_rating_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:PERIL").unwrap(), "missing {}; on screen: {:?}", "text:PERIL", app.screen().texts());
}
