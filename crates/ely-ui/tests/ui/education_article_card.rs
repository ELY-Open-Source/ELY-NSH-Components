//! 0830 EducationArticleCard: generated from compose; renders and answers its checks.

use ely_medical::{education_article_card};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(education_article_card().title("Sleep and blood pressure").summary("Why rest matters.").minutes(4).topic("Heart").on_read(move || said.set("read".into()))))
}

#[test]
fn education_article_card_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:Why rest matters.").unwrap(), "missing {}; on screen: {:?}", "text:Why rest matters.", app.screen().texts());
    app.press("text:READ ARTICLE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:read").unwrap(), "missing {}; on screen: {:?}", "text:said:read", app.screen().texts());
}
