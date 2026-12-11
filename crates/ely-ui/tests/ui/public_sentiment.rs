//! 2450 PublicSentiment: generated from compose; renders and answers its checks.

use ely_gov::{public_sentiment};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(public_sentiment().moods(vec![vec![30.0], vec![50.0], vec![20.0]]).days(vec!["Mon".into()]).authors(vec!["@riverside".into()]).posts(vec!["New bus lane works well".into()]).times(vec!["10:02".into()]).on_more(move || said.set("more".into())))))
}

#[test]
fn public_sentiment_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/^New bus lane works well$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^New bus lane works well$/i", app.screen().texts());
    app.press("text:LOAD OLDER POSTS").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:more").unwrap(), "missing {}; on screen: {:?}", "text:said:more", app.screen().texts());
}
