//! 1498 ProducerNotes: generated from compose; renders and answers its checks.

use ely_nsh_video::{producer_notes};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(producer_notes().notes("Cue guest at 12:30.").live(true))))
}

#[test]
fn producer_notes_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/cue guest/i").unwrap(), "missing {}; on screen: {:?}", "text:/cue guest/i", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("PN_AIR".into(), "QV0S0".into()), ("PN_COUNT".into(), "QV1S0 {n}".into()), ("PN_LABEL".into(), "QV2S0".into()), ("PN_NAMES".into(), "QV3S0 | QV3S1 | QV3S2 | QV3S3 | QV3S4 | QV3S5 | QV3S6 | QV3S7 | QV3S8 | QV3S9".into()), ("PN_OFF".into(), "QV4S0".into()), ("PN_ON".into(), "QV5S0".into()), ("PN_PLACEHOLDER".into(), "QV6S0".into()), ("PN_TOOLS".into(), "QV7S0 | QV7S1 | QV7S2 | QV7S3 | QV7S4 | QV7S5 | QV7S6 | QV7S7 | QV7S8 | QV7S9".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_video::copy::register();
    ely_nsh_base::copy::set("video", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(producer_notes().notes("Cue guest at 12:30.").live(true))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_video::copy::register(); ely_nsh_base::copy::set("video", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(producer_notes().notes("Cue guest at 12:30.").live(true))))
}

#[test]
fn producer_notes_overrides_copy() {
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
