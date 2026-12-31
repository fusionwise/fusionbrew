# FusionBrew

[Chinese](README_CN.md) · [Contributing](CONTRIBUTING.md) · [Security](SECURITY.md)

A native package manager for HarmonyOS PCs. The CLI validates local Formula records, resolves an exact package from a local catalog, and can explicitly install a verified local archive into a trusted private prefix on Unix.

Try `cargo run -p fbrew-cli -- examples ripgrep` with the non-installable fixture.

## Local checks

Requires Git, Make, Python 3.11+ and stable Rust (edition 2024), rustfmt and Clippy.

```sh
make setup
make check
```

Use `make lint`, `make test` or `make build` for individual stages. `make clean` removes generated output.

## Delivery

Pull requests and pushes to `main` run the checks. Tags matching `v*` repeat them and archive the build as a workflow artifact, not a public release.

License: [Apache-2.0](LICENSE).

The CLI reads `tap-index.json`, checks each manifest digest and reports the proposed content-addressed path. This does not verify publisher identity.

Explicit local installation verifies the archive against the Formula, accepts only a restricted file layout, stages and verifies it before atomically replacing `current/<name>`. A rejected upgrade preserves the active version. Store entries are keyed by version and archive digest.

```sh
cargo run -p fbrew-cli -- install /path/to/core-tap ripgrep \
    --archive /path/to/ripgrep.tar.gz --prefix /path/to/private-prefix
```

The prefix must be a real directory inaccessible to group and other users, or a new path whose parent already exists. Existing store, current, package and version parents must also be private real directories; symlinked parents are rejected. Relative prefixes are supported and activation links use absolute targets. This command requires a local Tap root and archive; it does not download, verify signatures, install a system command, provide a separate rollback command, or prove device execution.

## Engineering policy

[Organization rules for contributors and agents](AGENTS.md) · [Review process](CONTRIBUTING.md)
