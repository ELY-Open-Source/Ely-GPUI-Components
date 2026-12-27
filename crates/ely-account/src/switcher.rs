use std::rc::Rc;

use gpui::{
    AnyElement, App, Div, ElementId, FontWeight, ImageSource, InteractiveElement, IntoElement,
    MouseButton, ParentElement, RenderOnce, Role, SharedString, Stateful,
    StatefulInteractiveElement, Styled, Window, div, transparent_black,
};

use super::login::Run;
use crate::{
    data_display::{Avatar, Presence},
    menus::{Menu, MenuItem, menu_under},
    primitives::{FocusRing, Icon, IconName},
    theme::{ActiveTheme, AvatarSize, IconSize, Radius, TextSize},
    typography::Ellipsis,
};

type OnKey = Rc<dyn Fn(&SharedString, &mut Window, &mut App)>;

/// Someone signed in: a key, a name and an email, and a picture when there is one.
#[derive(Clone)]
pub struct Account {
    /// Tells it apart from the others.
    pub key: SharedString,
    /// Their name.
    pub name: SharedString,
    /// Their email.
    pub email: SharedString,
    /// Their picture.
    pub image: Option<ImageSource>,
}

/// A workspace or an organization: a key, a name, and a line such as its plan.
#[derive(Clone, Debug, PartialEq)]
pub struct Workspace {
    /// Tells it apart from the others.
    pub key: SharedString,
    /// Its name.
    pub name: SharedString,
    /// A line under it, such as its plan.
    pub detail: SharedString,
}

/// A name over a muted line, each cut to the room there is.
fn named(title: SharedString, detail: SharedString, cx: &App) -> Div {
    let theme = cx.theme();
    div()
        .flex_1()
        .min_w_0()
        .child(
            div()
                .font_weight(FontWeight::MEDIUM)
                .child(Ellipsis::new(title)),
        )
        .child(
            div()
                .text_size(theme.text_size(TextSize::Xs))
                .text_color(theme.colors.fg_muted)
                .child(Ellipsis::new(detail)),
        )
}

/// A row that opens a menu: what it shows, then a chevron. A press leaves focus where it was; Tab reaches it.
fn row(
    id: impl Into<ElementId>,
    name: SharedString,
    lead: impl IntoElement,
    text: Div,
    cx: &App,
) -> Stateful<Div> {
    let theme = cx.theme();
    let hover = theme.colors.hover;
    div()
        .id(id)
        .role(Role::Button)
        .aria_label(name)
        .flex()
        .items_center()
        .gap_2()
        .px_2()
        .py_1p5()
        .rounded(theme.radius(Radius::Md))
        .border_1()
        .border_color(transparent_black())
        .text_size(theme.text_size(TextSize::Sm))
        .tab_index(0)
        .focus_ring(cx)
        .hover(move |style| style.bg(hover))
        .on_mouse_down(MouseButton::Left, |_, window, _| window.prevent_default())
        .child(div().flex_none().child(lead))
        .child(text)
        .child(
            Icon::new(IconName::ChevronsUpDown)
                .size(IconSize::Sm)
                .color(theme.colors.fg_subtle),
        )
}

/// `trigger` opening `menu` under it.
fn opening(
    id: ElementId,
    menu: &Menu,
    trigger: Stateful<Div>,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    menu_under(
        id,
        menu,
        move |click| {
            trigger
                .on_click(move |event, window, cx| click(event, window, cx))
                .into_any_element()
        },
        window,
        cx,
    )
    .into_any_element()
}

/// The accounts signed in, the current one showing; its menu picks another or adds one.
///
/// ```
/// use ely_account::{Account, AccountSwitcher};
///
/// let ana = Account { key: "ana".into(), name: "Ana Silva".into(), email: "ana@example.com".into(), image: None };
/// let switcher = AccountSwitcher::new("accounts", [ana], "ana", |_key, _, _| {}).on_add(|_, _| {});
/// ```
#[derive(IntoElement)]
pub struct AccountSwitcher {
    id: ElementId,
    accounts: Vec<Account>,
    current: SharedString,
    on_select: OnKey,
    on_add: Option<Run>,
}

impl AccountSwitcher {
    /// A switcher under `id` over `accounts`, `current` showing; `on_select` gets the key picked.
    pub fn new(
        id: impl Into<ElementId>,
        accounts: impl IntoIterator<Item = Account>,
        current: impl Into<SharedString>,
        on_select: impl Fn(&SharedString, &mut Window, &mut App) + 'static,
    ) -> Self {
        let (accounts, current): (Vec<_>, SharedString) =
            (accounts.into_iter().collect(), current.into());
        Self {
            id: id.into(),
            accounts,
            current,
            on_select: Rc::new(on_select),
            on_add: None,
        }
    }

    /// Shows "Add account".
    pub fn on_add(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_add = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for AccountSwitcher {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = self.id;
        let on_select = self.on_select;
        let items = self.accounts.iter().enumerate().map(|(ix, account)| {
            let (key, pick) = (account.key.clone(), on_select.clone());
            MenuItem::radio(account.email.clone(), account.key == self.current).on_click(
                move |window, cx| {
                    crate::info!("account switcher: picked account {}", ix);
                    pick(&key, window, cx);
                },
            )
        });
        let title = crate::i18n::text(cx, "account.switcher.accounts", &[]);
        let mut menu = Menu::new().group(title, items.collect::<Vec<_>>());
        if let Some(add) = self.on_add {
            menu = menu.separator().item(
                MenuItem::new(crate::i18n::text(cx, "account.switcher.add", &[]))
                    .icon(IconName::UserPlus)
                    .on_click(move |window, cx| add(window, cx)),
            );
        }
        let now = self
            .accounts
            .into_iter()
            .find(|account| account.key == self.current);
        if now.is_none() {
            crate::error!(
                "account switcher {}: the current account is not listed; none current",
                id
            );
        }
        let name = now.as_ref().map_or_else(
            || crate::i18n::text(cx, "account.none", &[]),
            |now| now.name.clone(),
        );
        let mut avatar = Avatar::new((id.clone(), "avatar"), name.clone()).size(AvatarSize::Sm);
        if let Some(image) = now.as_ref().and_then(|now| now.image.clone()) {
            avatar = avatar.image(image);
        }
        let email = now.map(|now| now.email).unwrap_or_default();
        let trigger = row(
            (id.clone(), "trigger"),
            name.clone(),
            avatar,
            named(name, email, cx),
            cx,
        );
        opening(id, &menu, trigger, window, cx)
    }
}

/// The workspaces one belongs to, the current one showing; its menu picks another or makes one.
///
/// ```
/// use ely_account::{Workspace, WorkspaceSwitcher};
///
/// let acme = Workspace { key: "acme".into(), name: "Acme".into(), detail: "Pro plan".into() };
/// let switcher = WorkspaceSwitcher::new("workspaces", [acme], "acme", |_key, _, _| {});
/// ```
#[derive(IntoElement)]
pub struct WorkspaceSwitcher {
    id: ElementId,
    workspaces: Vec<Workspace>,
    current: SharedString,
    on_select: OnKey,
    on_create: Option<Run>,
}

impl WorkspaceSwitcher {
    /// A switcher under `id` over `workspaces`, `current` showing; `on_select` gets the key picked.
    pub fn new(
        id: impl Into<ElementId>,
        workspaces: impl IntoIterator<Item = Workspace>,
        current: impl Into<SharedString>,
        on_select: impl Fn(&SharedString, &mut Window, &mut App) + 'static,
    ) -> Self {
        let (workspaces, current): (Vec<_>, SharedString) =
            (workspaces.into_iter().collect(), current.into());
        Self {
            id: id.into(),
            workspaces,
            current,
            on_select: Rc::new(on_select),
            on_create: None,
        }
    }

    /// Shows "Create workspace".
    pub fn on_create(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_create = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for WorkspaceSwitcher {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = self.id;
        let on_select = self.on_select;
        let items: Vec<_> = self
            .workspaces
            .iter()
            .enumerate()
            .map(|(ix, each)| {
                let (key, pick) = (each.key.clone(), on_select.clone());
                MenuItem::radio(each.name.clone(), each.key == self.current).on_click(
                    move |window, cx| {
                        crate::info!("workspace switcher: picked workspace {}", ix);
                        pick(&key, window, cx);
                    },
                )
            })
            .collect();
        let title = crate::i18n::text(cx, "account.switcher.workspaces", &[]);
        let mut menu = Menu::new().group(title, items);
        if let Some(create) = self.on_create {
            menu = menu.separator().item(
                MenuItem::new(crate::i18n::text(cx, "account.switcher.create", &[]))
                    .icon(IconName::Plus)
                    .on_click(move |window, cx| create(window, cx)),
            );
        }
        let now = self
            .workspaces
            .into_iter()
            .find(|each| each.key == self.current);
        if now.is_none() {
            crate::error!(
                "workspace switcher {}: the current workspace is not listed; none current",
                id
            );
        }
        let name = now.as_ref().map_or_else(
            || crate::i18n::text(cx, "account.workspace.none", &[]),
            |now| now.name.clone(),
        );
        let mark = Avatar::new((id.clone(), "mark"), name.clone())
            .square()
            .size(AvatarSize::Sm);
        let detail = now.map(|now| now.detail).unwrap_or_default();
        let trigger = row(
            (id.clone(), "trigger"),
            name.clone(),
            mark,
            named(name, detail, cx),
            cx,
        );
        opening(id, &menu, trigger, window, cx)
    }
}

/// Someone's avatar that opens their menu: who is signed in over the owner's rows, and Sign out last.
///
/// ```
/// use ely_account::UserMenu;
///
/// let menu = UserMenu::new("me", "Ana Silva", "ana@example.com", |_, _| {});
/// ```
#[derive(IntoElement)]
pub struct UserMenu {
    id: ElementId,
    name: SharedString,
    email: SharedString,
    image: Option<ImageSource>,
    presence: Option<Presence>,
    items: Vec<MenuItem>,
    on_sign_out: Run,
}

impl UserMenu {
    /// A menu under `id` for `name` at `email`; `on_sign_out` gets the press on Sign out.
    pub fn new(
        id: impl Into<ElementId>,
        name: impl Into<SharedString>,
        email: impl Into<SharedString>,
        on_sign_out: impl Fn(&mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            id: id.into(),
            name: name.into(),
            email: email.into(),
            image: None,
            presence: None,
            items: Vec::new(),
            on_sign_out: Rc::new(on_sign_out),
        }
    }

    /// Their picture, in place of their initials.
    pub fn image(mut self, source: impl Into<ImageSource>) -> Self {
        self.image = Some(source.into());
        self
    }

    /// Where they stand, as a dot on the avatar.
    pub fn presence(mut self, presence: Presence) -> Self {
        self.presence = Some(presence);
        self
    }

    /// A row of the owner's, such as Profile or Settings.
    pub fn item(mut self, item: MenuItem) -> Self {
        self.items.push(item);
        self
    }
}

impl RenderOnce for UserMenu {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = self.id;
        let sign_out = self.on_sign_out;
        let signed_in = crate::i18n::text(cx, "account.menu.signed-in", &[("email", &self.email)]);
        let sign_out_label = crate::i18n::text(cx, "account.menu.sign-out", &[]);
        let menu = Menu::new().group(signed_in, self.items).separator().item(
            MenuItem::new(sign_out_label)
                .icon(IconName::LogOut)
                .on_click(move |window, cx| {
                    crate::info!("user menu: sign out");
                    sign_out(window, cx);
                }),
        );
        let name = self.name.clone();
        let mut avatar = Avatar::new((id.clone(), "avatar"), self.name).size(AvatarSize::Sm);
        if let Some(image) = self.image {
            avatar = avatar.image(image);
        }
        if let Some(presence) = self.presence {
            avatar = avatar.presence(presence);
        }
        let trigger = div()
            .id((id.clone(), "trigger"))
            .role(Role::Button)
            .aria_label(name)
            .rounded_full()
            .border_1()
            .border_color(transparent_black())
            .tab_index(0)
            .focus_ring(cx)
            .on_mouse_down(MouseButton::Left, |_, window, _| window.prevent_default())
            .child(avatar);
        menu_under(
            id,
            &menu,
            move |click| {
                trigger
                    .on_click(move |event, window, cx| click(event, window, cx))
                    .into_any_element()
            },
            window,
            cx,
        )
    }
}
