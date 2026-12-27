use std::rc::Rc;

use gpui::{
    AnyElement, App, Div, ElementId, FontWeight, InteractiveElement, IntoElement, ParentElement,
    RenderOnce, SharedString, Styled, Window, div, prelude::*, relative,
};
use jiff::{Timestamp, tz::TimeZone};
use smallvec::SmallVec;

use crate::{
    buttons::{ButtonVariant, IconButton},
    chat::FileMessage,
    data_display::Avatar,
    forms::OnValue,
    i18n,
    primitives::IconName,
    theme::{ActiveTheme, AvatarSize, ControlSize, TextSize},
    typography::{Ellipsis, format},
};

use super::item::{When, say};

pub(super) type OnFile = Rc<dyn Fn(&SharedString, usize, &mut Window, &mut App)>;

/// Someone a message is from or to: a name and an address.
#[derive(Clone, Debug, PartialEq)]
pub struct Contact {
    /// What it shows.
    pub name: SharedString,
    /// Where mail reaches them.
    pub address: SharedString,
}

impl Contact {
    /// Someone named `name` at `address`.
    pub fn new(name: impl Into<SharedString>, address: impl Into<SharedString>) -> Self {
        Self {
            name: name.into(),
            address: address.into(),
        }
    }
}

/// A message as a reader shows it: who sent it and to whom, when, its first words for when it folds, and its files by name and size.
#[derive(Clone, Debug, PartialEq)]
pub struct Message {
    /// Tells it apart from the others.
    pub key: SharedString,
    /// Who sent it.
    pub from: Contact,
    /// Who it went to.
    pub to: Vec<Contact>,
    /// Who got a copy.
    pub cc: Vec<Contact>,
    /// None when the message names no date.
    pub at: Option<Timestamp>,
    /// Its first words, for when it folds.
    pub snippet: SharedString,
    /// A size, or none while the file is not here.
    pub files: Vec<(SharedString, Option<u64>)>,
}

impl Message {
    /// A message keyed `key` from `from`, sent `at`, to nobody yet.
    pub fn new(key: impl Into<SharedString>, from: Contact, at: Timestamp) -> Self {
        Self {
            at: Some(at),
            ..Self::undated(key, from)
        }
    }

    /// A message that names no date; it reads as dateless.
    pub fn undated(key: impl Into<SharedString>, from: Contact) -> Self {
        Self {
            key: key.into(),
            from,
            to: Vec::new(),
            cc: Vec::new(),
            at: None,
            snippet: SharedString::default(),
            files: Vec::new(),
        }
    }

    /// Who it went to.
    pub fn to(mut self, contacts: impl IntoIterator<Item = Contact>) -> Self {
        self.to = contacts.into_iter().collect();
        self
    }

    /// Who got a copy.
    pub fn cc(mut self, contacts: impl IntoIterator<Item = Contact>) -> Self {
        self.cc = contacts.into_iter().collect();
        self
    }

    /// Its first words, for when it folds.
    pub fn snippet(mut self, text: impl Into<SharedString>) -> Self {
        self.snippet = text.into();
        self
    }

    /// A file it carries, by name and size in bytes.
    pub fn file(mut self, name: impl Into<SharedString>, bytes: u64) -> Self {
        self.files.push((name.into(), Some(bytes)));
        self
    }

    /// A file it carries that is not downloaded yet.
    pub fn file_waiting(mut self, name: impl Into<SharedString>) -> Self {
        self.files.push((name.into(), None));
        self
    }
}

/// Who a message went to, as a line: "to Ana Lima, Ben Ito · cc Dev Rao"; none when it names nobody.
pub(super) fn recipients(to: &[Contact], cc: &[Contact], cx: &App) -> Option<String> {
    let comma = i18n::text(cx, "mail.comma", &[]);
    let line = |key: &str, contacts: &[Contact]| {
        let names: Vec<&str> = contacts
            .iter()
            .map(|contact| contact.name.as_ref())
            .collect();
        (!names.is_empty()).then(|| i18n::text(cx, key, &[("names", &names.join(&comma))]))
    };
    let lines: Vec<SharedString> = [line("mail.to", to), line("mail.cc", cc)]
        .into_iter()
        .flatten()
        .collect();
    (!lines.is_empty()).then(|| lines.join(" · "))
}

/// When a message came, as the reader's language writes it.
pub(super) fn dated(at: Option<Timestamp>, zone: &TimeZone, cx: &App) -> SharedString {
    let Some(at) = at else {
        return i18n::text(cx, "mail.undated", &[]);
    };
    let day = at.to_zoned(zone.clone());
    let date = say(When::Date(day.year(), day.month(), day.day()), cx);
    let time = format::datetime(at, zone, "%H:%M").expect("a fixed pattern formats");
    i18n::text(cx, "mail.when", &[("date", &date), ("time", &time)])
}

/// What an open message can ask: a reply, a reply to all, a forward, and a file.
#[derive(Clone, Default)]
pub(super) struct Asks {
    pub reply: Option<OnValue>,
    pub reply_all: Option<OnValue>,
    pub forward: Option<OnValue>,
    pub open_file: Option<OnFile>,
    pub download: Option<OnFile>,
}

/// One message open: the sender's picture, name and address, who it went to, when, and replies, each only with its handler; then its words and its files.
pub(super) fn open_letter(
    id: &ElementId,
    message: &Message,
    body: SmallVec<[AnyElement; 2]>,
    zone: &TimeZone,
    asks: &Asks,
    cx: &App,
) -> Div {
    let theme = cx.theme();
    let colors = &theme.colors;
    let key = message.key.clone();
    let act = |name: &'static str, icon, tip: &'static str, ask: Option<OnValue>| {
        ask.map(|ask| {
            let (key, letter) = (key.clone(), id.clone());
            IconButton::new((id.clone(), format!("{name}-{key}")), icon)
                .variant(ButtonVariant::Ghost)
                .size(ControlSize::Sm)
                .tooltip(i18n::text(cx, tip, &[]))
                .on_click(move |_, window, cx| {
                    crate::info!("mail {}: {}", letter, name);
                    ask(&key, window, cx)
                })
        })
    };
    let many = message.to.len() + message.cc.len() > 1;
    let date = dated(message.at, zone, cx);
    let files = message.files.iter().enumerate().map(|(ix, (name, bytes))| {
        let file_id = (id.clone(), format!("file-{key}-{ix}"));
        let mut file = match bytes {
            Some(bytes) => FileMessage::new(file_id, name.clone(), *bytes)
                .download_tip(i18n::text(cx, "mail.file.save", &[])),
            None => FileMessage::new(file_id, name.clone(), 0).detail(i18n::text(
                cx,
                "mail.file.waiting",
                &[],
            )),
        };
        if let Some(open) = asks.open_file.clone() {
            let (key, letter) = (key.clone(), id.clone());
            file = file.on_open(move |window, cx| {
                crate::info!("mail {}: open file {}", letter, ix);
                open(&key, ix, window, cx)
            });
        }
        if let Some(download) = asks.download.clone() {
            let (key, letter) = (key.clone(), id.clone());
            file = file.on_download(move |window, cx| {
                crate::info!("mail {}: download file {}", letter, ix);
                download(&key, ix, window, cx)
            });
        }
        file
    });
    let avatar = Avatar::new(
        (id.clone(), format!("from-{key}")),
        message.from.name.clone(),
    )
    .size(AvatarSize::Md);
    let named = key.clone();
    div()
        .debug_selector(move || format!("letter {named}"))
        .flex()
        .flex_col()
        .gap_3()
        .child(
            div()
                .flex()
                .flex_wrap()
                .items_start()
                .justify_between()
                .gap_2()
                .child(
                    div()
                        .flex_1()
                        .min_w(theme.label_width())
                        .flex()
                        .gap_3()
                        .child(div().flex_none().child(avatar))
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .flex()
                                .flex_col()
                                .text_size(theme.text_size(TextSize::Sm))
                                .child(
                                    div()
                                        .flex()
                                        .items_baseline()
                                        .gap_2()
                                        .child(
                                            div()
                                                .flex_none()
                                                .max_w(theme.label_width())
                                                .text_size(theme.text_size(TextSize::Base))
                                                .font_weight(FontWeight::SEMIBOLD)
                                                .text_color(colors.fg)
                                                .child(Ellipsis::new(message.from.name.clone())),
                                        )
                                        .child(
                                            div()
                                                .flex_1()
                                                .min_w_0()
                                                .text_color(colors.fg_muted)
                                                .child(Ellipsis::new(message.from.address.clone())),
                                        ),
                                )
                                .children(recipients(&message.to, &message.cc, cx).map(|line| {
                                    div()
                                        .min_w_0()
                                        .text_color(colors.fg_muted)
                                        .child(Ellipsis::new(line))
                                })),
                        ),
                )
                .child(
                    div()
                        .flex_none()
                        .flex()
                        .items_center()
                        .gap_1()
                        .child(
                            div()
                                .pr_1()
                                .text_size(theme.text_size(TextSize::Xs))
                                .text_color(colors.fg_subtle)
                                .child(date),
                        )
                        .children(act(
                            "reply",
                            IconName::Reply,
                            "mail.reply",
                            asks.reply.clone(),
                        ))
                        .children(act(
                            "reply-all",
                            IconName::ReplyAll,
                            "mail.reply_all",
                            asks.reply_all.clone().filter(|_| many),
                        ))
                        .children(act(
                            "forward",
                            IconName::Forward,
                            "mail.forward",
                            asks.forward.clone(),
                        )),
                ),
        )
        .child(
            div()
                .flex()
                .flex_col()
                .gap_3()
                .text_size(theme.text_size(TextSize::Base))
                .line_height(relative(1.6))
                .text_color(colors.fg)
                .children(body),
        )
        .when(!message.files.is_empty(), |letter| {
            letter.child(div().flex().flex_wrap().gap_2().children(files))
        })
}

/// A message open for reading: its subject over the sender's picture, name and address, who it went to, when it came, and replies, each only with its handler; then its words and its files.
///
/// ```
/// use ely_mail::{Contact, MailReader, Message};
/// use gpui::ParentElement;
/// use jiff::Timestamp;
///
/// let ana = Contact::new("Ana Silva", "ana@example.com");
/// let at = Timestamp::from_second(1_700_000_000).unwrap();
/// let message = Message::new("m1", ana, at).to([Contact::new("Ben Ito", "ben@example.com")]);
/// let reader = MailReader::new("reader", "Friday", message)
///     .child("See you then.")
///     .on_reply(|_key, _, _| {});
/// ```
#[derive(IntoElement)]
pub struct MailReader {
    id: ElementId,
    subject: SharedString,
    message: Message,
    zone: Option<TimeZone>,
    body: SmallVec<[AnyElement; 2]>,
    asks: Asks,
}

impl MailReader {
    /// A reader under `id` for `message` about `subject`; the words come as children.
    pub fn new(
        id: impl Into<ElementId>,
        subject: impl Into<SharedString>,
        message: Message,
    ) -> Self {
        Self {
            id: id.into(),
            subject: subject.into(),
            message,
            zone: None,
            body: SmallVec::new(),
            asks: Asks::default(),
        }
    }

    /// The zone its date reads in; the system's otherwise.
    pub fn zone(mut self, zone: TimeZone) -> Self {
        self.zone = Some(zone);
        self
    }

    /// Gets the message's key.
    pub fn on_reply(
        mut self,
        handler: impl Fn(&SharedString, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.asks.reply = Some(Rc::new(handler));
        self
    }

    /// Offered when the message went to more than one; gets its key.
    pub fn on_reply_all(
        mut self,
        handler: impl Fn(&SharedString, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.asks.reply_all = Some(Rc::new(handler));
        self
    }

    /// Gets the message's key.
    pub fn on_forward(
        mut self,
        handler: impl Fn(&SharedString, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.asks.forward = Some(Rc::new(handler));
        self
    }

    /// A press on a file: the message's key and the file's place.
    pub fn on_open_file(
        mut self,
        handler: impl Fn(&SharedString, usize, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.asks.open_file = Some(Rc::new(handler));
        self
    }

    /// A file's button: download it, or save it once here.
    pub fn on_download(
        mut self,
        handler: impl Fn(&SharedString, usize, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.asks.download = Some(Rc::new(handler));
        self
    }
}

impl ParentElement for MailReader {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.body.extend(elements);
    }
}

impl RenderOnce for MailReader {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let zone = self.zone.unwrap_or_else(format::system_zone);
        let theme = cx.theme();
        div()
            .debug_selector(|| "mail-reader".into())
            .flex()
            .flex_col()
            .gap_4()
            .child(
                div()
                    .text_size(theme.text_size(TextSize::Xl))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(theme.colors.fg)
                    .child(self.subject),
            )
            .child(open_letter(
                &self.id,
                &self.message,
                self.body,
                &zone,
                &self.asks,
                cx,
            ))
    }
}
