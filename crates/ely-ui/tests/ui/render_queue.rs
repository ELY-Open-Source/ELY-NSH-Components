//! 1476 RenderQueue: generated from compose; renders and answers its checks.

use ely_nsh_video::{render_queue};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(render_queue().jobs(vec![vec!["Harbour v3".into(), "ProRes HQ".into(), "Waiting".into(), "—".into()]]).on_act(move |k: &u32| said.set(format!("act {k}").into())))))
}

#[test]
fn render_queue_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:START").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:act 0").unwrap(), "missing {}; on screen: {:?}", "text:said:act 0", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("RQ_ACTIONS".into(), "QV0S0".into()), ("RQ_COLUMNS".into(), "QV1S0 | QV1S1 | QV1S2 | QV1S3".into()), ("RQ_EMPTY".into(), "QV2S0".into()), ("RQ_KEYS".into(), "QV3S0 | QV3S1 | QV3S2".into()), ("RQ_SORT".into(), "QV4S0 {column}".into()), ("RQ_TABLE".into(), "QV5S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_video::copy::register();
    ely_nsh_base::copy::set("video", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(render_queue().jobs(vec![vec!["Harbour v3".into(), "ProRes HQ".into(), "Waiting".into(), "—".into()]]).on_act(move |k: &u32| said.set(format!("act {k}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_video::copy::register(); ely_nsh_base::copy::set("video", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(render_queue().jobs(vec![vec!["Harbour v3".into(), "ProRes HQ".into(), "Waiting".into(), "—".into()]]).on_act(move |k: &u32| said.set(format!("act {k}").into())))))
}

#[test]
fn render_queue_overrides_copy() {
    let pre_app = crate::start_bare::<PreCopyProbe>(nsh_core::time::Clock::manual(std::time::SystemTime::UNIX_EPOCH));
    let pre = crate::screen_texts(&pre_app);
    let mut live = crate::start_bare::<LiveCopyProbe>(nsh_core::time::Clock::manual(std::time::SystemTime::UNIX_EPOCH));
    let before = crate::screen_texts(&live);
    live.press_key("ctrl+shift+f12").unwrap();
    assert!(live.settle(), "the app never settled");
    let after = crate::screen_texts(&live);
    assert_eq!(after, pre, "live override diverged from pre-set mount");
    assert_ne!(after, before, "overriding copy did not change visible text");
    assert!(after.iter().any(|t| t.to_uppercase().contains("QV")), "missing override token on screen: {after:?}");
}
