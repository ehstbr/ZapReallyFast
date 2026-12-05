# Debian packaging

[Build ZapReallyFast DEB](.github/workflows/build-deb.yml) runs on every push to
`main` and can also be started manually. It builds on Debian 12 and uploads
an amd64 `.deb` with its checksum and source commit to GitHub Actions.

For a local build on Debian with the Rust and system dependencies installed,
run these commands from the repository root:

```sh
cargo build --locked --release
version=$(sed -n 's/^version = "\(.*\)"$/\1/p' Cargo.toml | head -n 1)
build_version="$version+zapreallyfast.$(git rev-parse --short=12 HEAD)"
bash packaging/unified-preview/build-deb.sh target/release/zapfast "$build_version" dist
```

The `zapreallyfast` package replaces the old `zapfast` package. It retains the
`zapfast` command and existing user data paths for compatible upgrades.
The upstream updater is disabled.
