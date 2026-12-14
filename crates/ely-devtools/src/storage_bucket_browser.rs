//! 1246 StorageBucketBrowser: an object storage bucket: a pick of bucket, how full it is on a lamp bar, an upload key, and the bucket's folders and objects to browse. (compose 849b3d11)

use ely_nsh_base::{ButtonVariant, FileBrowserVariant, LedBarVariant, SelectItem, SelectVariant, Size, StackVariant, button, file_browser, led_bar, select, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`StorageBucketBrowser`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct StorageBucketBrowserProps {
    /// The buckets.
    #[prop(default)]
    pub buckets: Prop<Vec<SharedString>>,
    /// How full the bucket is, 0 to 1.
    #[prop(default)]
    pub used: Prop<f64>,
    /// The folders from the bucket down to the one shown.
    #[prop(default)]
    pub path: Prop<Vec<SharedString>>,
    /// The folders in the one shown.
    #[prop(default)]
    pub folders: Prop<Vec<SharedString>>,
    /// The objects in the one shown: name, size in bytes, when it changed, kind.
    #[prop(default)]
    pub rows: Prop<Vec<Vec<SharedString>>>,
    /// A list or a grid.
    #[prop(default)]
    pub variant: Prop<StorageBucketBrowserVariant>,
}

/// The looks of [`StorageBucketBrowser`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum StorageBucketBrowserVariant {
    /// A list.
    #[default]
    List,
    /// A grid.
    Grid,
}

/// What a [`StorageBucketBrowser`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum StorageBucketBrowserEvent {
    /// Another bucket was picked.
    #[args(bucket)]
    Bucket(u32),
    /// Upload was pressed.
    Upload,
    /// A folder was opened.
    #[args(folder)]
    Enter(u32),
    /// An object was opened.
    #[args(object)]
    Open(u32),
    /// The path was cut back to this many folders.
    #[args(depth)]
    Navigate(u32),
}

/// an object storage bucket: a pick of bucket, how full it is on a lamp bar, an upload key, and the bucket's folders and objects to browse.
#[component]
pub fn StorageBucketBrowser(props: StorageBucketBrowserProps, cx: Scope<StorageBucketBrowserEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let at = signal(0u32);
            stack().variant(StackVariant::Column)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            select().label(copy::SG_BUCKET()).placeholder(copy::SG_PICK()).clear("").size(Size::Small).variant(SelectVariant::Outline)
                                .items(Prop::bind(move || props.buckets.with(|b| b.iter().enumerate().map(|(i, n)| SelectItem::new(i.to_string(), n.clone())).collect::<Vec<_>>())))
                                .value(Prop::bind(move || Some(SharedString::from(at.get().to_string()))))
                                .on_change(move |v: &String| { if let Ok(i) = v.parse::<u32>() { at.set(i); cx.emit(StorageBucketBrowserEvent::Bucket(i)) } })
                        )
                        .child(
                            led_bar().label(copy::SG_USED()).value(Prop::bind(move || props.used.get() as f32)).readout(copy::SG_READOUT()).segments(12).variant(LedBarVariant::Block).size(Size::Small)
                        )
                        .child(
                            button().label(copy::SG_UPLOAD()).variant(ButtonVariant::Primary).size(Size::Small).on_press(move || cx.emit(StorageBucketBrowserEvent::Upload))
                        )
                )
                .child(
                    file_browser().label(copy::SG_LABEL()).path(props.path).folders(props.folders).rows(props.rows).labels(ely_nsh_base::copy::parts_n(copy::SG_WORDS(), 6).into_iter().map(SharedString::from).collect::<Vec<_>>())
                        .variant(Prop::bind(move || match props.variant.get() { StorageBucketBrowserVariant::List => FileBrowserVariant::List, StorageBucketBrowserVariant::Grid => FileBrowserVariant::Grid }))
                        .on_enter(move |i: &u32| cx.emit(StorageBucketBrowserEvent::Enter(*i)))
                        .on_open(move |i: &u32| cx.emit(StorageBucketBrowserEvent::Open(*i)))
                        .on_navigate(move |i: &u32| cx.emit(StorageBucketBrowserEvent::Navigate(*i)))
                )
        })
    })
}
