# Contributing to FusionBrew

The fbrew CLI reads a directory of TOML manifests. Keep filesystem access in the CLI, parsing in fbrew-manifest and selection in fbrew-resolver. Never treat parsing as proof of artifact authenticity.

## Change process

1. Start a topic branch from `main`. Use English commit subjects such as `fix: reject invalid input`.
2. Add a regression case that fails before the fix. Keep indentation at four spaces, except for Make recipe tabs and tool-generated files.
3. Run `make setup` and `make check`. Include the exact verification commands in the pull request.
4. Update both READMEs and CHANGELOG.md for user-facing changes. Describe compatibility and rollback impact.

Use synthetic fixtures. Report security issues using [the private reporting process](SECURITY.md).

## Organization standards

Follow [AGENTS.md](AGENTS.md) and the [engineering guide](https://github.com/fusionwise/.github/blob/main/docs/engineering.md). Report the exact tested revision and clearly separate local, CI, device and production results.
