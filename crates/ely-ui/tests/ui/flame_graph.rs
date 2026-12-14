//! 1213 FlameGraph: generated from compose; renders and answers its checks.

use ely_nsh_devtools::{flame_graph};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(flame_graph().frames(vec!["main".into(), "render".into(), "layout".into()]).depths(vec![0, 1, 2]).millis(vec![100.0, 80.0, 30.0]).on_zoom(move |i: &u32| said.set(format!("zoom {i}").into())))))
}

#[test]
fn flame_graph_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:MAIN >> nth=2").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:RENDER >> nth=2").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:zoom 1").unwrap(), "missing {}; on screen: {:?}", "text:said:zoom 1", app.screen().texts());
    assert!(app.screen().matches("text:LAYOUT").unwrap(), "missing {}; on screen: {:?}", "text:LAYOUT", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("FG_ALL".into(), "QV0S0".into()), ("FG_EXPAND".into(), "QV1S0".into()), ("FG_FRAMES".into(), "QV2S0".into()), ("FG_LABEL".into(), "QV3S0".into()), ("FG_LEAF".into(), "QV4S0".into()), ("FG_MS".into(), "QV5S0 {n}".into()), ("FG_PATH".into(), "QV6S0".into()), ("FG_UNIT".into(), "QV7S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_devtools::copy::register();
    ely_nsh_base::copy::set("devtools", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(flame_graph().frames(vec!["main".into(), "render".into(), "layout".into()]).depths(vec![0, 1, 2]).millis(vec![100.0, 80.0, 30.0]).on_zoom(move |i: &u32| said.set(format!("zoom {i}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_devtools::copy::register(); ely_nsh_base::copy::set("devtools", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(flame_graph().frames(vec!["main".into(), "render".into(), "layout".into()]).depths(vec![0, 1, 2]).millis(vec![100.0, 80.0, 30.0]).on_zoom(move |i: &u32| said.set(format!("zoom {i}").into())))))
}

#[test]
fn flame_graph_overrides_copy() {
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
