//! 1283 GridSnapControl: generated from compose; renders and answers its checks.

use ely_nsh_audio::{grid_snap_control};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(grid_snap_control().grids(vec!["1/4".into(), "1/8".into()]).on_feel(move |i: &u32| said.set(format!("feel {i}").into())))))
}

#[test]
fn grid_snap_control_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:TRIPLET").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:feel 1").unwrap(), "missing {}; on screen: {:?}", "text:said:feel 1", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("GS_FEEL".into(), "QV0S0".into()), ("GS_FEELS".into(), "QV1S0 | QV1S1 | QV1S2".into()), ("GS_GRID".into(), "QV2S0".into()), ("GS_OFF".into(), "QV3S0".into()), ("GS_ON".into(), "QV4S0".into()), ("GS_SNAP".into(), "QV5S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_audio::copy::register();
    ely_nsh_base::copy::set("audio", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(grid_snap_control().grids(vec!["1/4".into(), "1/8".into()]).on_feel(move |i: &u32| said.set(format!("feel {i}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_audio::copy::register(); ely_nsh_base::copy::set("audio", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(grid_snap_control().grids(vec!["1/4".into(), "1/8".into()]).on_feel(move |i: &u32| said.set(format!("feel {i}").into())))))
}

#[test]
fn grid_snap_control_overrides_copy() {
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
