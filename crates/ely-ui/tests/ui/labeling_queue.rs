//! 2598 LabelingQueue: generated from compose; renders and answers its checks.

use ely_ai::{LabelingQueueVariant, labeling_queue};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child({ let item = signal(SharedString::from("Is this a refund request?")); view().child(ely_base::button().label("next").on_press(move || item.set("Is this spam?".into()))).child(scroll().h(px(1600.0)).child(labeling_queue().item(item).labels(vec!["Yes".into(), "No".into()]).done(4).total(10).variant(LabelingQueueVariant::Multi).on_skip(move || said.set("skip".into())).on_submit(move |v: &Vec<u32>| said.set(format!("submit {v:?}").into())))) }))
}

#[test]
fn labeling_queue_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/^Is this a refund request.$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^Is this a refund request.$/i", app.screen().texts());
    app.press("text:SKIP").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:skip").unwrap(), "missing {}; on screen: {:?}", "text:said:skip", app.screen().texts());
    app.press("text:/^Yes$/i").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:NEXT").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:/^Is this spam.$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^Is this spam.$/i", app.screen().texts());
    app.press("text:/^No$/i").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:SUBMIT LABEL").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:submit [1]").unwrap(), "missing {}; on screen: {:?}", "text:said:submit [1]", app.screen().texts());
}
