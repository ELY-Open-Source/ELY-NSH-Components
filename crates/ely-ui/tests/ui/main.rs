//! The `ely/ui` set run headless: a module per component, plus themes and conventions.

mod button;
mod conventions;
mod data_table;
mod dialog;
mod fader;
mod h_stack;
mod knob;
mod open_orders_table;
mod oscilloscope;
mod position_close_dialog;
mod text;
mod theme;
mod trading_hotkey_bar;

use std::sync::{Arc, Mutex};

use nsh_core::{MountBatch, MountItem, NodeId, Size, element::{Component, Root}, prelude::*};
use nsh_engine::EngineConfig;
use nsh_testing::Headless;

/// The mount items an app sent.
type Seen = Arc<Mutex<Vec<MountItem>>>;

/// `C` rendered headless on a phone-sized surface in the orthographic theme, its mount items recorded.
fn start<C: Component>() -> (Headless, Seen)
where
    C::Props: Default,
{
    let root = Root::of::<C>().tokens(ely_base::theme::tokens("orthographic").unwrap());
    let config = EngineConfig { viewport: Size::new(px(390.0), px(844.0)), ..EngineConfig::new(root) };
    let mut app = Headless::start(config).unwrap();
    let seen = Seen::default();
    let log = seen.clone();
    app.observe(move |_: &str, batch: &MountBatch| log.lock().unwrap().extend(batch.items.iter().cloned()));
    app.first_render().unwrap();
    assert!(app.settle(), "the app never settled");
    (app, seen)
}

/// The last frame the platforms got for view `id`.
fn frame(seen: &Seen, id: NodeId) -> Bounds<Points> {
    seen.lock().unwrap().iter().rev().find_map(|item| match item {
        MountItem::Frame { id: of, frame } if *of == id => Some(*frame),
        _ => None,
    }).unwrap()
}
