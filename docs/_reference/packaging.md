---
title: Debian packaging
description: How the fork builds its Debian package.
nav_order: 20
---

The [Build ZapReallyFast DEB workflow](https://github.com/ehstbr/ZapReallyFast/actions/workflows/build-deb.yml)
builds on Debian 12 and uploads an amd64 `.deb` after each successful build.
The workflow runs on pushes to `main` and can also be started manually.
The ZIP includes the package, a SHA-256 checksum, and the source commit.

See the [maintainer packaging guide](https://github.com/ehstbr/ZapReallyFast/blob/main/PACKAGING.md)
for the local build command.
