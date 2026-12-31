# Changelog

## Unreleased

- Add explicit local archive installation on Unix with verified staging, content-addressed storage and package-level atomic activation.
- Reject unsafe archive layouts and preserve the active version when an upgrade fails. Enforce effective PAX member sizes, reject symlinked private-prefix parents and support relative prefixes with usable activation links. Publisher verification, downloads and device validation remain out of scope.

- Establish the initial FusionBrew project and verification workflow.

- Adopt FusionWise policy v1, local checks and the shared Ubuntu verification job.
