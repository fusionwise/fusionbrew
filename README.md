# FusionBrew

[Chinese](README_CN.md) · [Contributing](CONTRIBUTING.md) · [Security](SECURITY.md)

A native package manager for HarmonyOS PCs. This first build validates local Formula records and resolves an exact package from a local catalog. It does not install software.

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

The CLI reads `tap-index.json`, checks each manifest digest and reports the proposed content-addressed path. This does not verify the publisher or install the artifact.

## Engineering policy

[Organization rules for contributors and agents](AGENTS.md) · [Review process](CONTRIBUTING.md)
