//! Experimental multi-account inbox. Account-specific folders remain in chats.rs.
use egui::{Rect, Sense, Vec2, pos2, vec2};

use crate::app::App;
use crate::i18n::{Locale, gettext};
use crate::model::{Action, ChatFilter};
use crate::theme::{self, Icon};
use crate::unified_inbox::{self, InboxChatId};

use super::focus::{Stop, TabStop};
use super::widgets;

pub(super) fn all_accounts(locale: Locale) -> &'static str {
    // Temporary translation for the prototype; use the normal catalog workflow
    // before release, without regenerating unrelated translations.
    match locale {
        Locale::PortugueseBrazil | Locale::PortuguesePortugal => "Todas as contas",
        _ => "All accounts",
    }
}

pub(super) fn account_accent(
    account: &crate::account::Account,
    palette: &theme::Palette,
) -> egui::Color32 {
    account.settings.accent_rgb.map_or_else(
        || palette.avatar(crate::util::hue(account.id.as_str())),
        |[r, g, b]| egui::Color32::from_rgb(r, g, b),
    )
}

pub(super) fn scope_bar(app: &mut App, ui: &mut egui::Ui) {
    let palette = app.palette;
    let multiple = app.can_select_global_inbox();
    let global = app.global_inbox_selected();
    let total: usize = app.accounts.iter().map(unified_inbox::unread_count).sum();
    let _ = widgets::chip_scroll_row(ui, "inbox-account-scopes", |ui| {
        ui.horizontal(|ui| {
            if multiple {
                let (rect, response) = ui.allocate_exact_size(vec2(36.0, 28.0), Sense::click());
                let response = response.tab_stop(Stop::InboxScope);
                theme::reveal_focus(&response);
                if global || response.hovered() {
                    widgets::row_highlight(
                        ui,
                        &palette,
                        rect,
                        if global {
                            palette.surface_active
                        } else {
                            palette.surface_hover
                        },
                    );
                }
                theme::paint_icon(ui, Icon::Archive, rect, 17.0, palette.text);
                let label = all_accounts(app.locale);
                response.widget_info(|| {
                    egui::WidgetInfo::selected(egui::Role::Button, ui.is_enabled(), global, label)
                });
                if total > 0 {
                    widgets::badge(
                        ui,
                        &palette,
                        rect.right_top() + vec2(-6.0, 7.0),
                        u32::try_from(total).unwrap_or(u32::MAX),
                        false,
                    );
                }
                if response.on_hover_text(label).clicked() {
                    app.actions.push(Action::SetInboxScope(None));
                }
            }
            for (index, account) in app.accounts.iter_mut().enumerate() {
                if !account.is_linked() {
                    continue;
                }
                let name = account.display_label(app.locale);
                let me = account.me.clone().unwrap_or_default();
                let image = (!me.is_empty()).then(|| account.avatar(&me)).flatten();
                let count = unified_inbox::unread_count(account);
                let mut label = format!("{name} · {count}");
                if !account.settings.notifications {
                    label.push_str(", ");
                    label.push_str(&gettext(app.locale, "notifications muted"));
                }
                let (rect, response) = ui
                    .push_id(("inbox-account", account.id.as_str()), |ui| {
                        ui.allocate_exact_size(vec2(36.0, 28.0), Sense::click())
                    })
                    .inner;
                let response = response.tab_stop(Stop::OtherAccount(index));
                theme::reveal_focus(&response);
                let avatar = Rect::from_center_size(rect.center(), Vec2::splat(22.0));
                widgets::paint_avatar(ui, &palette, avatar, &name, &me, image.as_deref());
                ui.painter().circle_stroke(
                    avatar.center(),
                    12.0,
                    egui::Stroke::new(
                        if !global && index == app.active {
                            2.5
                        } else {
                            1.2
                        },
                        account_accent(account, &palette),
                    ),
                );
                if count > 0 {
                    widgets::badge(
                        ui,
                        &palette,
                        rect.right_top() + vec2(-7.0, 8.0),
                        u32::try_from(count).unwrap_or(u32::MAX),
                        false,
                    );
                }
                response.widget_info(|| {
                    egui::WidgetInfo::selected(
                        egui::Role::Button,
                        ui.is_enabled(),
                        !global && index == app.active,
                        &label,
                    )
                });
                let detail = account
                    .phone()
                    .map_or(label.clone(), |phone| format!("{label}\n{phone}"));
                response.context_menu(|ui| {
                    let notifications = account.settings.notifications;
                    let label = if notifications {
                        gettext(app.locale, "Mute notifications")
                    } else {
                        gettext(app.locale, "Unmute notifications")
                    };
                    if widgets::menu_item(
                        ui,
                        &palette,
                        Some(if notifications {
                            Icon::BellOff
                        } else {
                            Icon::Bell
                        }),
                        &label,
                    ) {
                        app.actions.push(Action::SetAccountNotifications(
                            account.id.clone(),
                            !notifications,
                        ));
                        ui.close();
                    }
                });
                if response.on_hover_text(detail).clicked() {
                    app.actions
                        .push(Action::SetInboxScope(Some(account.id.clone())));
                }
            }
            if theme::icon_button(
                ui,
                Icon::Plus,
                16.0,
                palette.secondary,
                palette.text,
                &gettext(app.locale, "Add account"),
            )
            .tab_stop(Stop::AddAccount)
            .clicked()
            {
                app.actions.push(Action::AddAccount);
            }
        });
    });
    ui.add_space(3.0);
}

pub(super) fn search_and_filters(app: &mut App, ui: &mut egui::Ui) {
    let palette = app.palette;
    let width = ui.available_width();
    let response = widgets::search_field(
        ui,
        app.locale,
        &palette,
        egui::Id::unique("unified-chat-search"),
        &mut app.unified_search,
        gettext(app.locale, "Search").as_ref(),
        width,
    )
    .tab_stop(Stop::Search);
    if app.focus_search && ui.is_enabled() {
        app.focus_search = false;
        response.request_focus();
    }
    ui.add_space(5.0);
    let _ = widgets::chip_scroll_row(ui, "unified-chat-filters", |ui| {
        ui.horizontal(|ui| {
            for filter in ChatFilter::EVERY {
                if widgets::filter_chip(
                    ui,
                    &palette,
                    filter.label(app.locale).as_ref(),
                    0,
                    app.unified_filter == filter,
                )
                .clicked()
                {
                    app.actions.push(Action::SetUnifiedFilter(filter));
                }
            }
        });
    });
}

pub(super) fn list(app: &mut App, ui: &mut egui::Ui, compact: bool) {
    let rows = unified_inbox::rows(&app.accounts, app.unified_filter, &app.unified_search);
    if rows.is_empty() && !compact {
        widgets::empty_state(
            ui,
            &app.palette,
            Icon::MessageCircle,
            &gettext(app.locale, "No chats yet"),
            &gettext(app.locale, "Choose All to see every chat."),
        );
        return;
    }
    let height = if compact { 52.0 } else { theme::ROW_HEIGHT };
    ui.spacing_mut().item_spacing.y = 0.0;
    let carried = if ui.is_enabled() {
        app.scroll_route.take(crate::app::ScrollPane::Chats)
    } else {
        0.0
    };
    let output = egui::ScrollArea::vertical()
        .id_salt(if compact {
            "unified-chat-rail"
        } else {
            "unified-chat-list"
        })
        .auto_shrink([false, false])
        .min_scrolled_height(0.0)
        .show_rows(ui, height, rows.len(), |ui, range| {
            if carried != 0.0 {
                ui.scroll_with_delta_animation(
                    vec2(0.0, carried),
                    egui::style::ScrollAnimation::none(),
                );
            }
            for key in &rows[range] {
                ui.push_id(
                    ("unified-chat", key.account.as_str(), key.chat.as_str()),
                    |ui| {
                        row(app, ui, key, compact, height);
                    },
                );
            }
        });
    app.scroll_route
        .place(crate::app::ScrollPane::Chats, output.inner_rect);
}

fn row(app: &mut App, ui: &mut egui::Ui, key: &InboxChatId, compact: bool, height: f32) {
    let palette = app.palette;
    let locale = app.locale;
    let selected = app.account().id == key.account && app.open_chat.as_ref() == Some(&key.chat);
    let Some(index) = app.accounts.iter().position(|a| a.id == key.account) else {
        return;
    };
    let account = &mut app.accounts[index];
    let Some(chat) = account
        .chats
        .iter()
        .find(|c| c.id == key.chat && !c.locked && !c.archived)
        .cloned()
    else {
        return;
    };
    let title = unified_inbox::title(account, &chat);
    let owner = account.display_label(locale);
    let (rect, response) =
        ui.allocate_exact_size(vec2(ui.available_width(), height), Sense::click());
    theme::reveal_focus(&response);
    response.widget_info(|| {
        egui::WidgetInfo::selected(
            egui::Role::Button,
            ui.is_enabled(),
            selected,
            format!("{title} · {owner} · {}", chat.unread),
        )
    });
    if ui.is_rect_visible(rect) {
        if selected || response.hovered() {
            widgets::row_highlight(
                ui,
                &palette,
                rect,
                if selected {
                    palette.surface_active
                } else {
                    palette.surface_hover
                },
            );
        }
        let center = if compact {
            rect.center()
        } else {
            pos2(rect.left() + 38.0, rect.center().y)
        };
        let avatar = Rect::from_center_size(center, Vec2::splat(if compact { 36.0 } else { 48.0 }));
        let picture = account.avatar(&key.chat);
        widgets::paint_avatar(ui, &palette, avatar, &title, &key.chat, picture.as_deref());
        let size = if compact { 16.0 } else { 20.0 };
        let badge_center = avatar.right_bottom() - vec2(size * 0.28, size * 0.28);
        paint_account_badge(ui, &palette, account, &owner, badge_center, size);
        if !compact {
            let left = rect.left() + 76.0;
            let right = rect.right() - 14.0;
            let stamp = if chat.last_activity > 0 {
                crate::util::chat_stamp(locale, chat.last_activity)
            } else {
                String::new()
            };
            let stamp = ui
                .painter()
                .layout_no_wrap(stamp, theme::regular(11.5), palette.dim);
            ui.painter().galley(
                pos2(right - stamp.size().x, rect.top() + 14.0),
                stamp.clone(),
                palette.dim,
            );
            let name_width = (right - left - stamp.size().x - 8.0).max(0.0);
            widgets::line(ui, &title, theme::medium(14.5), palette.text, name_width, 1).paint(
                ui,
                pos2(left, rect.top() + 14.0),
                palette.text,
            );
            let unread_width = widgets::unread_indicator(
                ui,
                &palette,
                pos2(right - 10.0, rect.top() + 46.0),
                chat.unread,
                chat.marked_unread,
                chat.muted(crate::util::now()),
            );
            let preview = chat.last.as_ref().map_or("", |last| last.summary.as_str());
            widgets::line(
                ui,
                preview,
                theme::regular(12.5),
                palette.secondary,
                (right - left - unread_width - 8.0).max(0.0),
                1,
            )
            .paint(ui, pos2(left, rect.top() + 38.0), palette.secondary);
        } else if chat.looks_unread() {
            widgets::unread_indicator(
                ui,
                &palette,
                avatar.right_top(),
                chat.unread,
                chat.marked_unread,
                chat.muted(crate::util::now()),
            );
        }
    }
    let detail = account
        .phone()
        .map_or_else(|| owner.clone(), |phone| format!("{owner}\n{phone}"));
    let response = response.on_hover_text(format!("{title}\n{detail}"));
    if response.clicked() {
        app.actions.push(Action::OpenUnifiedChat {
            account: key.account.clone(),
            chat: key.chat.clone(),
        });
    }

    // Menu labels and availability use the owner without switching the visible account.
    let previous = std::mem::replace(&mut app.active, index);
    let first_menu_action = app.actions.len();
    super::chats::show_row_menu(app, ui, &chat, &response);
    app.active = previous;
    if app.actions.len() > first_menu_action {
        let actions = app.actions.split_off(first_menu_action);
        app.actions.push(Action::UnifiedChatMenu {
            account: key.account.clone(),
            chat: key.chat.clone(),
            actions,
        });
    }
}

pub(super) fn paint_account_badge(
    ui: &egui::Ui,
    palette: &theme::Palette,
    account: &mut crate::account::Account,
    owner: &str,
    center: egui::Pos2,
    size: f32,
) {
    let me = account.me.clone().unwrap_or_default();
    let picture = (!me.is_empty()).then(|| account.avatar(&me)).flatten();
    let badge = Rect::from_center_size(center, Vec2::splat(size));
    ui.painter()
        .circle_filled(center, size / 2.0 + 2.0, palette.panel);
    widgets::paint_avatar(ui, palette, badge, owner, &me, picture.as_deref());
    ui.painter().circle_stroke(
        center,
        size / 2.0 + 0.8,
        egui::Stroke::new(1.5, account_accent(account, palette)),
    );
}

/// Each section draws with its owner's data. Clicks retain that owner when
/// they leave the frame, including when two accounts have the same contact.
pub(super) fn account_sections(app: &mut App, ui: &mut egui::Ui) {
    let selected = app.active;
    let search = app.communities_search.clone();
    let mut stop_index = 0;
    egui::ScrollArea::vertical().id_salt(("account-sections", app.page == crate::model::Page::Updates)).show(ui, |ui| {
        for index in 0..app.accounts.len() {
            if !app.accounts[index].is_linked() {
                continue;
            }
            let owner = app.accounts[index].id.clone();
            let name = app.accounts[index].display_label(app.locale);
            let color = account_accent(&app.accounts[index], &app.palette);
            app.active = index;
            let first = app.actions.len();
            ui.push_id(owner.as_str(), |ui| {
                ui.colored_label(color, name);
                if app.page == crate::model::Page::Updates {
                    super::updates::section(app, ui, selected == index);
                } else {
                    super::communities::section(app, ui, &search, &mut stop_index);
                }
            });
            let actions = app.actions.split_off(first);
            app.actions.extend(actions.into_iter().map(|action|
                Action::AccountListAction(owner.clone(), Box::new(action))
            ));
        }
    });
    app.active = selected;
}
