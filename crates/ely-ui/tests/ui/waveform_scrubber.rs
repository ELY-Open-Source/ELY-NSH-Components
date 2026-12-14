//! 2010 WaveformScrubber: generated from compose; renders and answers its checks.

use ely_nsh_media::{waveform_scrubber};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(waveform_scrubber().peaks(vec![0.2, 0.8, 0.5]).at(65.0).length(300.0))))
}

#[test]
fn waveform_scrubber_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:1:05").unwrap(), "missing {}; on screen: {:?}", "text:1:05", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("WS_LABEL".into(), "QV0S0".into()), ("WS_WORDS".into(), "QV1S0 {time} | QV1S1 {start} {end} | QV1S2 | QV1S3".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_media::copy::register();
    ely_nsh_base::copy::set("media", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(waveform_scrubber().peaks(vec![0.2, 0.8, 0.5]).at(65.0).length(300.0))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_media::copy::register(); ely_nsh_base::copy::set("media", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(waveform_scrubber().peaks(vec![0.2, 0.8, 0.5]).at(65.0).length(300.0))))
}

#[test]
fn waveform_scrubber_overrides_copy() {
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
