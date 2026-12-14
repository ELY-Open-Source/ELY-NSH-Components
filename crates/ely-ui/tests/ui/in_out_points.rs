//! 1392 InOutPoints: generated from compose; renders and answers its checks.

use ely_nsh_video::{in_out_points};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(in_out_points().duration(20.0).points(vec![2.0, 8.0]).on_clear(move || said.set("clear".into())))))
}

#[test]
fn in_out_points_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:6.00 s").unwrap(), "missing {}; on screen: {:?}", "text:6.00 s", app.screen().texts());
    app.press("text:CLEAR").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:clear").unwrap(), "missing {}; on screen: {:?}", "text:said:clear", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("IO_ACTIONS".into(), "QV0S0".into()), ("IO_FACTS".into(), "QV1S0".into()), ("IO_KEYS".into(), "QV2S0 | QV2S1".into()), ("IO_RANGE".into(), "QV3S0".into()), ("IO_SECONDS".into(), "QV4S0 {value}".into()), ("IO_TERMS".into(), "QV5S0 | QV5S1 | QV5S2".into()), ("IO_THUMBS".into(), "QV6S0 | QV6S1".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_video::copy::register();
    ely_nsh_base::copy::set("video", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(in_out_points().duration(20.0).points(vec![2.0, 8.0]).on_clear(move || said.set("clear".into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_video::copy::register(); ely_nsh_base::copy::set("video", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(in_out_points().duration(20.0).points(vec![2.0, 8.0]).on_clear(move || said.set("clear".into())))))
}

#[test]
fn in_out_points_overrides_copy() {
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
