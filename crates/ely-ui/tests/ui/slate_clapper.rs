//! 1461 SlateClapper: generated from compose; renders and answers its checks.

use ely_video::{slate_clapper};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(slate_clapper().facts(vec!["Harbour".into(), "A004".into(), "12A".into(), "M. Ito".into()]).take(3).on_clap(move |t: &u32| said.set(format!("clap {t}").into())))))
}

#[test]
fn slate_clapper_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:CLAP SLATE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:clap 3").unwrap(), "missing {}; on screen: {:?}", "text:said:clap 3", app.screen().texts());
    assert!(app.screen().matches("label:/4/").unwrap(), "missing {}; on screen: {:?}", "label:/4/", app.screen().texts());
}
