---
title: Download
description: Get the ZapFast Debian package for amd64.
nav_order: 1
---

Download the artifact ZIP from the latest successful
[Build Linux DEB run](https://github.com/ehstbr/zapfast/actions/workflows/build-deb.yml).
Extract the ZIP and install the included package:

```sh
sudo apt install ./zapfast_*.deb
```

The package targets amd64 on Debian and compatible Ubuntu releases.
The artifact includes a SHA-256 checksum and the source commit.
