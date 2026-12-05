---
title: Getting Started
description: Install ZapReallyFast, link your phone, and load chat history.
nav_order: 2
---

## Install

The [Download page](/download/) has the Debian amd64 package. The package
installs a launcher entry and the app icon.

To build from source on Debian or Ubuntu, install the development packages:

```sh
sudo apt install build-essential pkg-config cmake perl clang libclang-dev libasound2-dev libpipewire-0.3-dev libxkbcommon-dev libwayland-dev libgl1-mesa-dev
git clone https://github.com/ehstbr/ZapReallyFast.git
cd ZapReallyFast
cargo build --release --locked
```

The Rust toolchain is pinned in `rust-toolchain.toml`. To package the resulting
binary, see the [maintainer packaging guide](https://github.com/ehstbr/ZapReallyFast/blob/main/PACKAGING.md).

## Link with your phone

On first launch, ZapReallyFast follows your system appearance. Choose another theme
in **Settings > Appearance**; ZapReallyFast remembers your choice.

ZapReallyFast links as a companion device, like WhatsApp Web. Start it and either:

- scan the QR code with your phone (WhatsApp, **Settings**, **Linked
  devices**, **Link a device**). The phone's camera app also reads the code
  and opens **Linked devices** in WhatsApp, or
- click **Link with phone number** and enter the eight-character code on your
  phone.

The link survives restarts. Your phone does not need to stay on the same
network or be online to read messages already stored in ZapReallyFast.

Several numbers can stay linked in one window. Click your own picture at the
bottom of the rail beside the chat list to switch between them or to add
another (**Settings >
Account > Add account** works too); a dot on it means another number has
unread chats. `Ctrl+Shift+A` (Command+Shift+A on macOS) switches to the next
number. Each number keeps its own keys, archive, media, and
notification, receipt, download, and wallpaper settings. To silence a number
without unlinking it, click the bell beside it in the switcher: it stays
connected and its chats stay readable, but it sends no desktop notifications
until you click the bell again. A muted number shows a crossed-out bell there,
and its unread chats count toward neither the dot nor the app icon's badge.

## Message history

After linking, the phone sends recent history. The chat list appears within
seconds, and messages can take a few minutes to finish loading. ZapReallyFast stores
new messages in its own archive. When you scroll past the stored history,
ZapReallyFast asks your phone for older messages. The phone must be online. When an
older page arrives, the message you are reading stays where it is, so you can
keep scrolling up from the same spot.

## Try it in your own chat

Use WhatsApp's **Message yourself** chat to try messages, reactions, edits,
voice messages, and attachments privately.
