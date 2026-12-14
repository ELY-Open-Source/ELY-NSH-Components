//! 2502 BodycamFootage: generated from compose; renders and answers its checks.

use ely_nsh_gov::{bodycam_footage};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(bodycam_footage().clips(vec!["Stop on Elm Rd".into(), "Market call".into()]).lines(vec!["PC Zhao 09:14".into(), "PC Lin 11:02".into()]).on_mark(move |i: &u32| said.set(format!("mark {i}").into())))))
}

#[test]
fn bodycam_footage_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:/^Market call$/i").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:BOOKMARK CLIP").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:mark 1").unwrap(), "missing {}; on screen: {:?}", "text:said:mark 1", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("BF_CLIPS".into(), "QV0S0".into()), ("BF_MARK".into(), "QV1S0".into()), ("BF_NONE".into(), "QV2S0".into()), ("BF_PLAYER".into(), "QV3S0 | QV3S1 | QV3S2 | QV3S3 | QV3S4 | QV3S5 | QV3S6 | QV3S7 | QV3S8 | QV3S9 | QV3S10 | QV3S11 | QV3S12".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_gov::copy::register();
    ely_nsh_base::copy::set("gov", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(bodycam_footage().clips(vec!["Stop on Elm Rd".into(), "Market call".into()]).lines(vec!["PC Zhao 09:14".into(), "PC Lin 11:02".into()]).on_mark(move |i: &u32| said.set(format!("mark {i}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_gov::copy::register(); ely_nsh_base::copy::set("gov", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(bodycam_footage().clips(vec!["Stop on Elm Rd".into(), "Market call".into()]).lines(vec!["PC Zhao 09:14".into(), "PC Lin 11:02".into()]).on_mark(move |i: &u32| said.set(format!("mark {i}").into())))))
}

#[test]
fn bodycam_footage_overrides_copy() {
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
