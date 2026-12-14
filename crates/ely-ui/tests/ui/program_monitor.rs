//! 1400 ProgramMonitor: generated from compose; renders and answers its checks.

use ely_nsh_video::{program_monitor};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(program_monitor().name("Main edit").at(61.0).on_fit(move |i: &u32| said.set(format!("fit {i}").into())))))
}

#[test]
fn program_monitor_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("label:/00:01:01:00/").unwrap(), "missing {}; on screen: {:?}", "label:/00:01:01:00/", app.screen().texts());
    app.press("text:100%").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:fit 2").unwrap(), "missing {}; on screen: {:?}", "text:said:fit 2", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("PM_FITS".into(), "QV0S0 | QV0S1 | QV0S2".into()), ("PM_KEYS".into(), "QV1S0 | QV1S1 | QV1S2 | QV1S3 | QV1S4 | QV1S5 | QV1S6 | QV1S7".into()), ("PM_LIVE".into(), "QV2S0".into()), ("PM_PAUSE".into(), "QV3S0".into()), ("PM_PAUSED".into(), "QV4S0".into()), ("PM_PLAY".into(), "QV5S0".into()), ("PM_POSITION".into(), "QV6S0".into()), ("PM_TIMECODE".into(), "QV7S0 {t}".into()), ("PM_VIEW".into(), "QV8S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_video::copy::register();
    ely_nsh_base::copy::set("video", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(program_monitor().name("Main edit").at(61.0).on_fit(move |i: &u32| said.set(format!("fit {i}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_video::copy::register(); ely_nsh_base::copy::set("video", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(program_monitor().name("Main edit").at(61.0).on_fit(move |i: &u32| said.set(format!("fit {i}").into())))))
}

#[test]
fn program_monitor_overrides_copy() {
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
