import logging
from pathlib import Path
import re
import subprocess
from urllib.parse import unquote, urlsplit


def check(doc, root):
    text = doc.read_text(encoding="utf-8")
    errors = []
    if not text.startswith("# ") or not text.endswith("\n"):
        errors.append("expected an H1 and a final newline")
    if len(re.findall(r"^```", text, flags=re.MULTILINE)) % 2:
        errors.append("unclosed code fence")
    links = re.findall(r"\]\(([^)]+)\)", text)
    links.extend(re.findall(r"^\[[^\]]+\]:\s*(\S+)", text, flags=re.MULTILINE))
    for link in links:
        ref = urlsplit(link)
        if ref.scheme or ref.netloc:
            continue
        target = (doc.parent / unquote(ref.path)).resolve() if ref.path else doc.resolve()
        if not target.is_relative_to(root.resolve()) or not target.exists():
            errors.append(f"broken local link: {link}")
        elif ref.fragment and target.suffix == ".md":
            titles = re.findall(r"^#{1,6} (.+)", target.read_text(), re.MULTILINE)
            ids = {re.sub(r"[^\w -]", "", title.lower()).replace(" ", "-") for title in titles}
            if unquote(ref.fragment) not in ids:
                errors.append(f"unknown section: {link}")
    return errors


if __name__ == "__main__":
    logging.basicConfig(level=logging.INFO)
    files = subprocess.check_output(
        ["git", "ls-files", "-z", "--cached", "--others", "--exclude-standard", "--", "*.md"]
    ).decode().split("\0")
    docs = [Path(name) for name in files if name]
    failed = False
    for path in docs:
        for error in check(path, Path.cwd()):
            logging.error("%s: %s", path, error)
            failed = True
    logging.info("Checked %d Markdown files", len(docs))
    raise SystemExit(int(failed or not docs))
