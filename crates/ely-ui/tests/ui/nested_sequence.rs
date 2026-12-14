//! 1405 NestedSequence: generated from compose; renders and answers its checks.

use ely_nsh_video::{nested_sequence};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(nested_sequence().path(vec!["Main edit".into(), "Opening".into()]).clips(vec!["Pier wide".into()]).lengths(vec!["0:08".into()]).on_flatten(move || said.set("flatten".into())))))
}

#[test]
fn nested_sequence_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/opening/i").unwrap(), "missing {}; on screen: {:?}", "text:/opening/i", app.screen().texts());
    app.press("text:FLATTEN").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:flatten").unwrap(), "missing {}; on screen: {:?}", "text:said:flatten", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("NS_EMPTY".into(), "QV0S0".into()), ("NS_EXPAND".into(), "QV1S0".into()), ("NS_FLATTEN".into(), "QV2S0".into()), ("NS_LIST".into(), "QV3S0".into()), ("NS_META".into(), "QV4S0".into()), ("NS_TRAIL".into(), "QV5S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_video::copy::register();
    ely_nsh_base::copy::set("video", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(nested_sequence().path(vec!["Main edit".into(), "Opening".into()]).clips(vec!["Pier wide".into()]).lengths(vec!["0:08".into()]).on_flatten(move || said.set("flatten".into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_video::copy::register(); ely_nsh_base::copy::set("video", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(nested_sequence().path(vec!["Main edit".into(), "Opening".into()]).clips(vec!["Pier wide".into()]).lengths(vec!["0:08".into()]).on_flatten(move || said.set("flatten".into())))))
}

#[test]
fn nested_sequence_overrides_copy() {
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
