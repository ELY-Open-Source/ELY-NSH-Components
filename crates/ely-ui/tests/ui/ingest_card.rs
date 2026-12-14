//! 1430 IngestCard: generated from compose; renders and answers its checks.

use ely_nsh_video::{ingest_card};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(ingest_card().card("A CAM 004").used(72.0).facts(vec!["48".into(), "212 GB".into(), "Venice 2".into()]).on_offload(move || said.set("offload".into())))))
}

#[test]
fn ingest_card_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:212 GB").unwrap(), "missing {}; on screen: {:?}", "text:212 GB", app.screen().texts());
    app.press("text:OFFLOAD CARD").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:offload").unwrap(), "missing {}; on screen: {:?}", "text:said:offload", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("IC_FACTS".into(), "QV0S0".into()), ("IC_META".into(), "QV1S0".into()), ("IC_OFFLOAD".into(), "QV2S0".into()), ("IC_PERCENT".into(), "QV3S0 {value}".into()), ("IC_TERMS".into(), "QV4S0 | QV4S1 | QV4S2".into()), ("IC_USED".into(), "QV5S0".into()), ("IC_VERIFY".into(), "QV6S0".into()), ("IC_VERIFY_HINT".into(), "QV7S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_video::copy::register();
    ely_nsh_base::copy::set("video", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(ingest_card().card("A CAM 004").used(72.0).facts(vec!["48".into(), "212 GB".into(), "Venice 2".into()]).on_offload(move || said.set("offload".into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_video::copy::register(); ely_nsh_base::copy::set("video", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(ingest_card().card("A CAM 004").used(72.0).facts(vec!["48".into(), "212 GB".into(), "Venice 2".into()]).on_offload(move || said.set("offload".into())))))
}

#[test]
fn ingest_card_overrides_copy() {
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
