//! 2581 DataSourceSync: generated from compose; renders and answers its checks.

use ely_ai::{data_source_sync};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(data_source_sync().sources(vec!["Drive".into(), "Notion".into()]).last(vec!["5 min ago".into(), "1 h ago".into()]).states(vec![0, 2]).on_sync(move |i: &u32| said.set(format!("sync {i}").into())))))
}

#[test]
fn data_source_sync_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/^1 h ago$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^1 h ago$/i", app.screen().texts());
    app.press("text:SYNC NOW >> nth=1").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:sync 1").unwrap(), "missing {}; on screen: {:?}", "text:said:sync 1", app.screen().texts());
}
