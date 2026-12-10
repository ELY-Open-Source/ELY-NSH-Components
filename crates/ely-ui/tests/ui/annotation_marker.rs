//! 1082 AnnotationMarker: generated from compose; renders and answers its checks.

use ely_saas::{annotation_marker};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(700.0)).child(annotation_marker().series(vec!["MRR".into()]).values(vec![vec![1.0, 2.0]]).ticks(vec!["Mon".into(), "Tue".into()]).notes(vec!["Launch".into()]).at(vec![1]).on_select(move |i: &u32| said.set(format!("note {i}").into())))))
}

#[test]
fn annotation_marker_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:LAUNCH").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:note 0").unwrap(), "missing {}; on screen: {:?}", "text:said:note 0", app.screen().texts());
}
