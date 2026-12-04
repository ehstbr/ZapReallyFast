//! Account-aware, read-only projection of the ordinary chat inbox.
//! The source of truth remains each account; no archive or session is merged.
use crate::account::Account;
use crate::model::{AccountId, Chat, ChatFilter, ChatId};

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct InboxChatId {
    pub account: AccountId,
    pub chat: ChatId,
}

/// The account's own contact book must be used, never the active account's.
pub fn title(account: &Account, chat: &Chat) -> String {
    if chat.is_group() {
        return chat.name.clone();
    }
    account
        .contacts
        .get(&chat.id)
        .and_then(|contact| contact.display_name())
        .map(str::to_owned)
        .unwrap_or_else(|| chat.name.clone())
}

fn eligible(chat: &Chat, draft: bool, search: bool, filter: ChatFilter) -> bool {
    !chat.locked
        && !chat.archived
        && filter.matches(chat)
        && (search
            || chat.kind != crate::model::ChatKind::Direct
            || !chat.never_messaged()
            || chat.pinned
            || chat.favorite
            || chat.looks_unread()
            || !chat.labels.is_empty()
            || draft)
}

/// Inbox rows are chronological after pinned chats; ties are deterministic.
/// Only row identities are copied. A duplicate JID in a second account is a
/// distinct chat, with independent unread state, drafts, and avatars.
pub fn rows(accounts: &[Account], filter: ChatFilter, query: &str) -> Vec<InboxChatId> {
    let needle = crate::util::search_key(query.trim());
    let mut entries = Vec::new();
    for account in accounts.iter().filter(|account| account.is_linked()) {
        for chat in &account.chats {
            let draft = account
                .drafts
                .get(&chat.id)
                .is_some_and(|s| !s.trim().is_empty())
                || account.attachment_drafts.contains_key(&chat.id)
                || account.open_chat.as_ref() == Some(&chat.id);
            if !eligible(chat, draft, !needle.is_empty(), filter) {
                continue;
            }
            if !needle.is_empty()
                && !crate::util::search_key(&title(account, chat)).contains(&needle)
                && !chat.phone().is_some_and(|phone| phone.contains(&needle))
                && !chat
                    .last
                    .as_ref()
                    .is_some_and(|last| crate::util::search_key(&last.summary).contains(&needle))
            {
                continue;
            }
            entries.push((account, chat));
        }
    }
    entries.sort_by(|(a, x), (b, y)| {
        y.pinned
            .cmp(&x.pinned)
            .then_with(|| {
                if x.pinned && y.pinned {
                    y.pinned_at.cmp(&x.pinned_at)
                } else {
                    std::cmp::Ordering::Equal
                }
            })
            .then_with(|| y.last_activity.cmp(&x.last_activity))
            .then_with(|| a.id.as_str().cmp(b.id.as_str()))
            .then_with(|| x.id.cmp(&y.id))
    });
    entries
        .into_iter()
        .map(|(account, chat)| InboxChatId {
            account: account.id.clone(),
            chat: chat.id.clone(),
        })
        .collect()
}

/// Unread count of visible ordinary chats, including muted chats. This is
/// deliberately not the tray's notification-oriented count.
pub fn unread_count(account: &Account) -> usize {
    if !account.is_linked() {
        return 0;
    }
    account
        .chats
        .iter()
        .filter(|chat| eligible(chat, false, false, ChatFilter::Unread))
        .count()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{backend::LinkStatus, paths::AppDirs, settings::AccountSettings};

    #[test]
    fn unified_inbox_isolates_duplicate_chats_and_excludes_private_folders() {
        let dir = tempfile::tempdir().unwrap();
        let dirs = AppDirs::under(dir.path());
        let make = |id: &str| {
            let (mut a, _) = Account::detached(
                &dirs,
                AccountId::parse(id).unwrap(),
                AccountSettings::default(),
            )
            .unwrap();
            a.link = LinkStatus::Connected;
            a
        };
        let mut first = make("1");
        let mut second = make("2");
        let mut same = Chat::new("15550000001@s.whatsapp.net".into(), "Fixture".into());
        same.last_activity = 1;
        same.unread = 1;
        first.chats.push(same.clone());
        same.last_activity = 2;
        second.chats.push(same.clone());
        let mut locked = Chat::new(
            "15550000002@s.whatsapp.net".into(),
            "Private fixture".into(),
        );
        locked.locked = true;
        locked.unread = 9;
        second.chats.push(locked.clone());
        locked.id = "15550000003@s.whatsapp.net".into();
        locked.locked = false;
        locked.archived = true;
        first.chats.push(locked);
        let accounts = [first, second];
        let result = rows(&accounts, ChatFilter::All, "");
        assert_eq!(result.len(), 2);
        assert_eq!(result[0].account.as_str(), "2");
        assert_eq!(result[0].chat, result[1].chat);
        assert_ne!(result[0], result[1]);
        assert_eq!(rows(&accounts, ChatFilter::Unread, "fixture"), result);
        assert!(rows(&accounts, ChatFilter::All, "Private fixture").is_empty());
        assert_eq!(unread_count(&accounts[0]), 1);
        assert_eq!(unread_count(&accounts[1]), 1);
    }
}
