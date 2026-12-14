//! 1382 MasteringChain: generated from compose; renders and answers its checks.

use ely_nsh_audio::{mastering_chain};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(mastering_chain().stages(vec!["EQ".into(), "Limiter".into()]).notes(vec!["Tone".into(), "Level".into()]).current(1).readings(vec!["-14 LUFS".into(), "-1 dBTP".into(), "6 LU".into()]).on_compare(move |v: &bool| said.set(format!("ab {v}").into())))))
}

#[test]
fn mastering_chain_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:-14 LUFS").unwrap(), "missing {}; on screen: {:?}", "text:-14 LUFS", app.screen().texts());
    app.press("text:BYPASS CHAIN").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:ab true").unwrap(), "missing {}; on screen: {:?}", "text:said:ab true", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("MG_CHAIN".into(), "QV0S0".into()), ("MG_COMPARE".into(), "QV1S0".into()), ("MG_DONE".into(), "QV2S0 {step}".into()), ("MG_LOUDNESS".into(), "QV3S0".into()), ("MG_STEP".into(), "QV4S0 {n} {total} {step}".into()), ("MG_TERMS".into(), "QV5S0 | QV5S1 | QV5S2".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_audio::copy::register();
    ely_nsh_base::copy::set("audio", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(mastering_chain().stages(vec!["EQ".into(), "Limiter".into()]).notes(vec!["Tone".into(), "Level".into()]).current(1).readings(vec!["-14 LUFS".into(), "-1 dBTP".into(), "6 LU".into()]).on_compare(move |v: &bool| said.set(format!("ab {v}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_audio::copy::register(); ely_nsh_base::copy::set("audio", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(mastering_chain().stages(vec!["EQ".into(), "Limiter".into()]).notes(vec!["Tone".into(), "Level".into()]).current(1).readings(vec!["-14 LUFS".into(), "-1 dBTP".into(), "6 LU".into()]).on_compare(move |v: &bool| said.set(format!("ab {v}").into())))))
}

#[test]
fn mastering_chain_overrides_copy() {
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
