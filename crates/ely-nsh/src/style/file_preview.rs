//! FilePreview: a file shown by what its name says it holds — image, video, audio, text, PDF in a web view — or its name and Open; PdfViewer is its PDF look.

use nsh_base::theme;
use nsh_core::{
    element::{ImageSrc, ResizeMode, is_desktop},
    platform::Os,
    prelude::*,
};

use super::{
    audio_player::audio_player,
    button::button,
    scroll_area::scroll_area,
    tokens::{FONT_MONO, LINE, RADIUS, SPACE, SPACE_SMALL, Size, TEXT_CAPTION},
    typography::{body, label},
    video_frame::video_frame,
};
use crate::{
    alias, copy,
    headless::files::{FileKind, Handoff, handoff, kind},
};

/// The look of a [`FilePreview`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum FilePreviewVariant {
    /// Shown by what the name says the file holds.
    #[default]
    Default,
    /// A PDF in the platform's web view, whatever the name.
    Pdf,
}

/// The props of [`FilePreview`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct FilePreviewProps {
    /// The file's name with its extension; also what screen readers call it.
    #[prop(default)]
    pub name: Prop<SharedString>,
    /// Where the file is: a URL the platform loads.
    #[prop(default)]
    pub src: Prop<SharedString>,
    /// A text file's contents; the app reads the file.
    #[prop(default)]
    pub text: Prop<SharedString>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<FilePreviewVariant>,
    /// Small, default or large.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// What a [`FilePreview`] shows for a file.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Shown {
    Image,
    Video,
    Audio,
    Text,
    Pdf,
    /// The name and Open: no preview here.
    Open,
}

/// What shows for `name` in `variant`; Android's web view renders no PDF, so a PDF opens in its app there (A72).
pub fn shown(name: &str, variant: FilePreviewVariant, android: bool) -> Shown {
    let pdf = if android { Shown::Open } else { Shown::Pdf };
    if variant == FilePreviewVariant::Pdf {
        return pdf;
    }
    match kind(name) {
        FileKind::Image => Shown::Image,
        FileKind::Video => Shown::Video,
        FileKind::Audio => Shown::Audio,
        FileKind::Text => Shown::Text,
        FileKind::Pdf => pdf,
        FileKind::Other => Shown::Open,
    }
}

fn height(size: Size) -> f32 {
    match size {
        Size::Small => 240.0,
        Size::Default => 360.0,
        Size::Large => 480.0,
    }
}

/// Each kind composes a base component or an NSH element; Open hands the file to the platform.
#[component]
pub fn FilePreview(props: FilePreviewProps) -> impl IntoElement {
    let android = os() == Os::Android;
    let what = move || shown(&props.name.get(), props.variant.get(), android);
    let tall = move || px(height(props.size.get()));
    let failed = signal(false);
    let broken = signal(false);
    effect(move || {
        props.src.with(|_| ());
        failed.set(false);
        broken.set(false);
    });
    let out = move || handoff(&props.src.get(), is_desktop());
    let open = move || {
        let src = props.src.get_untracked().to_string();
        let way = untracked(out);
        spawn(async move {
            let done = match way {
                Handoff::Open => open_url(src.clone())
                    .await
                    .then_some(())
                    .ok_or_else(|| "the platform opened nothing".to_string()),
                Handoff::Reveal(path) => reveal_path(path).await,
                Handoff::Nothing => Ok(()),
            };
            if let Err(error) = &done {
                log::error!(target: "ely_nsh::file_preview", "{src} did not leave the app: {error}");
            }
            failed.set(done.is_err());
        });
    };
    let lost = move |message: &str| {
        log::error!(target: "ely_nsh::file_preview", "{:?} failed to load: {message}", props.name.get_untracked());
        broken.set(true);
    };
    let is = move |k: Shown| move || what() == k;
    let picture = move || {
        image(move || ImageSrc::from(props.src.get().to_string()))
            .w_full()
            .h(tall())
            .object_fit(ResizeMode::Contain)
            .role(AccessibilityRole::Image)
            .label(props.name)
            .on_error(lost)
    };
    let film = move || video_frame().src(props.src).label(props.name);
    let sound = move || {
        audio_player()
            .src(props.src)
            .title(props.name)
            .size(props.size)
    };
    let words = move || {
        view().h(tall()).child(
            scroll_area().label(props.name).child(
                text(props.text)
                    .font_family(FONT_MONO.family)
                    .text_size(TEXT_CAPTION)
                    .text_color(move || theme().foreground)
                    .p(SPACE_SMALL),
            ),
        )
    };
    let page = move || {
        web_view(move || props.src.get().to_string())
            .w_full()
            .h(tall())
            .rounded(RADIUS)
            .border(LINE)
            .border_color(move || theme().border)
            .on_error(lost)
    };
    let elsewhere = move || {
        view()
            .flex_col()
            .items_start()
            .gap(SPACE_SMALL)
            .py(SPACE)
            .child(body(SharedString::from(copy::FILE_NO_PREVIEW)))
            .child(when(failed, || {
                body(SharedString::from(copy::FILE_OPEN_FAILED)).text_color(move || theme().primary)
            }))
            .child(when(
                move || out() != Handoff::Nothing,
                move || {
                    button()
                        .label(move || {
                            SharedString::from(match out() {
                                Handoff::Reveal(_) => copy::FILE_REVEAL,
                                _ => copy::FILE_OPEN,
                            })
                        })
                        .on_press(open)
                },
            ))
    };
    view()
        .flex_col()
        .gap(SPACE_SMALL)
        .role(AccessibilityRole::Group)
        .label(props.name)
        .child(label(props.name))
        .child(when(broken, || {
            body(SharedString::from(copy::FILE_PREVIEW_FAILED))
                .text_color(move || theme().foreground)
        }))
        .child(when(move || !broken.get() && is(Shown::Image)(), picture))
        .child(when(is(Shown::Video), film))
        .child(when(is(Shown::Audio), sound))
        .child(when(is(Shown::Text), words))
        .child(when(move || !broken.get() && is(Shown::Pdf)(), page))
        .child(when(is(Shown::Open), elsewhere))
}

alias!(
    FilePreview,
    FilePreviewVariant::Pdf,
    #[doc = "A PDF in the platform's web view, which pages and zooms it; on Android it opens in the PDF app."]
    PdfViewer
);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_name_picks_the_preview_and_pdfs_open_out_on_android() {
        let default = FilePreviewVariant::Default;
        assert_eq!(shown("cover.png", default, false), Shown::Image);
        assert_eq!(shown("notes.md", default, false), Shown::Text);
        assert_eq!(shown("score.pdf", default, false), Shown::Pdf);
        assert_eq!(shown("score.pdf", default, true), Shown::Open);
        assert_eq!(shown("session.als", default, false), Shown::Open);
        assert_eq!(
            shown("anything", FilePreviewVariant::Pdf, false),
            Shown::Pdf
        );
    }
}
