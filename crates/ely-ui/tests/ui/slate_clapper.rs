//! 1461 SlateClapper: generated from compose; renders and answers its checks.

use ely_nsh_video::{slate_clapper};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(slate_clapper().facts(vec!["Harbour".into(), "A004".into(), "12A".into(), "M. Ito".into()]).take(3).on_clap(move |t: &u32| said.set(format!("clap {t}").into())))))
}

#[test]
fn slate_clapper_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:CLAP SLATE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:clap 3").unwrap(), "missing {}; on screen: {:?}", "text:said:clap 3", app.screen().texts());
    assert!(app.screen().matches("label:/4/").unwrap(), "missing {}; on screen: {:?}", "label:/4/", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("SL_CLAP".into(), "QV0S0".into()), ("SL_TERMS".into(), "QV1S0 | QV1S1 | QV1S2 | QV1S3".into()), ("SL_TIMECODE".into(), "QV2S0".into()), ("SL_TITLE".into(), "QV3S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_video::copy::register();
    ely_nsh_base::copy::set("video", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(slate_clapper().facts(vec!["Harbour".into(), "A004".into(), "12A".into(), "M. Ito".into()]).take(3).on_clap(move |t: &u32| said.set(format!("clap {t}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_video::copy::register(); ely_nsh_base::copy::set("video", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(slate_clapper().facts(vec!["Harbour".into(), "A004".into(), "12A".into(), "M. Ito".into()]).take(3).on_clap(move |t: &u32| said.set(format!("clap {t}").into())))))
}

#[test]
fn slate_clapper_overrides_copy() {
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
