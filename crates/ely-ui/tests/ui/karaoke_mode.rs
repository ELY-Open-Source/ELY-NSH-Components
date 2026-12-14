//! 1664 KaraokeMode: generated from compose; renders and answers its checks.

use ely_nsh_car::{karaoke_mode};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(karaoke_mode().lyrics(vec!["Open road ahead".into()]).times(vec![0.0]).at(1.0).mics(vec![-12.0, -30.0]))))
}

#[test]
fn karaoke_mode_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/open road ahead/i").unwrap(), "missing {}; on screen: {:?}", "text:/open road ahead/i", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("KM_CHANNELS".into(), "QV0S0 | QV0S1".into()), ("KM_ECHO".into(), "QV1S0".into()), ("KM_LABEL".into(), "QV2S0".into()), ("KM_MICS".into(), "QV3S0".into()), ("KM_OFF".into(), "QV4S0".into()), ("KM_TRACK".into(), "QV5S0".into()), ("KM_WORDS".into(), "QV6S0 | QV6S1 | QV6S2 | QV6S3 {value}".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_car::copy::register();
    ely_nsh_base::copy::set("car", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(karaoke_mode().lyrics(vec!["Open road ahead".into()]).times(vec![0.0]).at(1.0).mics(vec![-12.0, -30.0]))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_car::copy::register(); ely_nsh_base::copy::set("car", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(karaoke_mode().lyrics(vec!["Open road ahead".into()]).times(vec![0.0]).at(1.0).mics(vec![-12.0, -30.0]))))
}

#[test]
fn karaoke_mode_overrides_copy() {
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
