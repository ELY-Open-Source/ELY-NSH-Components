//! 1177 ReadmeRenderer: generated from compose; renders and answers its checks.

use ely_devtools::{readme_renderer};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(readme_renderer().source("# Ely\nA kit.\n## Install\n- cargo add ely\n```\nnsh run\n```").on_jump(move |i: &u32| said.set(format!("jump {i}").into())))))
}

#[test]
fn readme_renderer_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:A kit.").unwrap(), "missing {}; on screen: {:?}", "text:A kit.", app.screen().texts());
    app.press("text:/^install$/i >> nth=0").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:jump 1").unwrap(), "missing {}; on screen: {:?}", "text:said:jump 1", app.screen().texts());
}
