//! 1859 GifPicker: generated from compose; renders and answers its checks.

use ely_social::{gif_picker};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(gif_picker().terms(vec!["yes".into(), "wow".into()]).on_search(move |v: &String| said.set(format!("find {v}").into())))))
}

#[test]
fn gif_picker_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:WOW").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:find wow").unwrap(), "missing {}; on screen: {:?}", "text:said:find wow", app.screen().texts());
}
