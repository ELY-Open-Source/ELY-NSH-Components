//! 1080 FunnelPanel: generated from compose; renders and answers its checks.

use ely_nsh_saas::{funnel_panel};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(funnel_panel().stages(vec!["Visit".into(), "Sign up".into()]).values(vec![200.0, 50.0]).unit("people").on_segment(move |i: &u32| said.set(format!("segment {i}").into()))))
}

#[test]
fn funnel_panel_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:25.0%").unwrap(), "missing {}; on screen: {:?}", "text:25.0%", app.screen().texts());
    app.press("text:SELF-SERVE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:segment 1").unwrap(), "missing {}; on screen: {:?}", "text:said:segment 1", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("FN_CHART".into(), "QV0S0".into()), ("FN_SEGMENT".into(), "QV1S0".into()), ("FN_SEGMENTS".into(), "QV2S0 | QV2S1 | QV2S2".into()), ("FN_STEPS".into(), "QV3S0".into()), ("FN_TITLE".into(), "QV4S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_saas::copy::register();
    ely_nsh_base::copy::set("saas", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(funnel_panel().stages(vec!["Visit".into(), "Sign up".into()]).values(vec![200.0, 50.0]).unit("people").on_segment(move |i: &u32| said.set(format!("segment {i}").into()))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_saas::copy::register(); ely_nsh_base::copy::set("saas", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(funnel_panel().stages(vec!["Visit".into(), "Sign up".into()]).values(vec![200.0, 50.0]).unit("people").on_segment(move |i: &u32| said.set(format!("segment {i}").into()))))
}

#[test]
fn funnel_panel_overrides_copy() {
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
