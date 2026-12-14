//! 1391 Playhead: generated from compose; renders and answers its checks.

use ely_nsh_video::{playhead};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(playhead().at(10.0).duration(60.0).fps(25.0).on_seek(move |s: &f64| said.set(format!("seek {s:.2}").into())))))
}

#[test]
fn playhead_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("label:/00:00:10:00/").unwrap(), "missing {}; on screen: {:?}", "label:/00:00:10:00/", app.screen().texts());
    app.press("text:+1 FRAME").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:seek 10.04").unwrap(), "missing {}; on screen: {:?}", "text:said:seek 10.04", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("PH_KEYS".into(), "QV0S0 | QV0S1".into()), ("PH_LOADED".into(), "QV1S0".into()), ("PH_RAIL".into(), "QV2S0".into()), ("PH_STEP".into(), "QV3S0".into()), ("PH_TIMECODE".into(), "QV4S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_video::copy::register();
    ely_nsh_base::copy::set("video", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(playhead().at(10.0).duration(60.0).fps(25.0).on_seek(move |s: &f64| said.set(format!("seek {s:.2}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_video::copy::register(); ely_nsh_base::copy::set("video", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(playhead().at(10.0).duration(60.0).fps(25.0).on_seek(move |s: &f64| said.set(format!("seek {s:.2}").into())))))
}

#[test]
fn playhead_overrides_copy() {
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
