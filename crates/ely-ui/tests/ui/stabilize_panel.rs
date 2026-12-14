//! 1421 StabilizePanel: generated from compose; renders and answers its checks.

use ely_nsh_video::{stabilize_panel};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(stabilize_panel().smoothing(50.0).progress(30.0).on_analyze(move || said.set("analyze".into())))))
}

#[test]
fn stabilize_panel_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:ANALYZE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:analyze").unwrap(), "missing {}; on screen: {:?}", "text:said:analyze", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("SB_ANALYSIS".into(), "QV0S0".into()), ("SB_ANALYZE".into(), "QV1S0".into()), ("SB_METHOD".into(), "QV2S0".into()), ("SB_METHODS".into(), "QV3S0 | QV3S1".into()), ("SB_PERCENT".into(), "QV4S0 {value}".into()), ("SB_RING".into(), "QV5S0 {value}".into()), ("SB_SMOOTHING".into(), "QV6S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_video::copy::register();
    ely_nsh_base::copy::set("video", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(stabilize_panel().smoothing(50.0).progress(30.0).on_analyze(move || said.set("analyze".into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_video::copy::register(); ely_nsh_base::copy::set("video", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(stabilize_panel().smoothing(50.0).progress(30.0).on_analyze(move || said.set("analyze".into())))))
}

#[test]
fn stabilize_panel_overrides_copy() {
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
