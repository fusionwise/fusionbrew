import logging
from pathlib import Path
import re

required = (
    "AGENTS.md",
    "CLAUDE.md",
    "README.md",
    "README_CN.md",
    "LICENSE",
    "Makefile",
    "CONTRIBUTING.md",
    "SECURITY.md",
    "CHANGELOG.md",
    ".editorconfig",
    ".github/workflows/ci.yml",
    ".github/workflows/release.yml",
    ".github/PULL_REQUEST_TEMPLATE.md",
    ".github/dependabot.yml",
)


def audit(root):
    errors = []
    for name in required:
        path = root / name
        if not path.is_file() or path.is_symlink() or not path.read_text().strip():
            errors.append(f"Missing or invalid: {name}")
    if errors:
        return errors
    for name, token in (
        ("CLAUDE.md", "@AGENTS.md"),
        ("CONTRIBUTING.md", "(AGENTS.md)"),
        (".github/PULL_REQUEST_TEMPLATE.md", "AGENTS.md"),
        ("Makefile", "python3 scripts/check_policy.py"),
    ):
        if token not in (root / name).read_text():
            errors.append(f"{name} must include {token}")
    for path in sorted((root / ".github/workflows").glob("*")):
        if path.suffix not in {".yml", ".yaml"}:
            continue
        text = path.read_text()
        if not re.search(r"^ +contents: read$", text, re.M):
            errors.append(f"{path.name}: declare contents: read")
        if re.search(
            r"^\s*(?:permissions: write-all|[\w-]+: write|pull_request_target:)", text, re.M
        ):
            errors.append(f"{path.name}: privileged workflow requires policy review")
        for runner in re.findall(r"^\s*runs-on:\s*(\S+)", text, re.M):
            if runner != "ubuntu-24.04":
                errors.append(f"{path.name}: unsupported runner {runner}")
        for ref in re.findall(r"^\s*(?:-\s*)?uses:\s*(\S+)", text, re.M):
            if not ref.startswith("./") and not re.fullmatch(r"[\w./-]+@[a-f0-9]{40}", ref):
                errors.append(f"{path.name}: unpinned action {ref}")
    return errors


if __name__ == "__main__":
    logging.basicConfig(level=logging.INFO)
    violations = audit(Path.cwd())
    for violation in violations:
        logging.error("%s", violation)
    logging.info("FusionWise policy: %d violations", len(violations))
    raise SystemExit(int(bool(violations)))
