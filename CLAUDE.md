# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## FusionBrew

The fbrew CLI reads a directory of TOML manifests. Keep filesystem access in the CLI, parsing in fbrew-manifest and selection in fbrew-resolver. Never treat parsing as proof of artifact authenticity.

@AGENTS.md

## Verification

- Prerequisites: stable Rust (edition 2024), rustfmt and Clippy. Run `make setup` first.
- Full gate: `make check`. Isolate with `make lint`, `make build` or `make test`.
- Focused verification: `cargo test -p fbrew-resolver rejects_duplicate_names`.
- `make dist` stages CI artifacts, not a deployment.

Use English for GitHub content and README.md; keep README_CN.md aligned. See [conventions](CONTRIBUTING.md).

The CLI consumes a v1 core tap root, not a bare formula directory. Keep fixture hashes in sync with raw manifest bytes.
