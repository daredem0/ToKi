"""Check ToKi's trace links, evidence and frozen snapshots offline."""

import argparse
import re
import sys
from collections import Counter
from functools import cache
from hashlib import sha256
from pathlib import Path
from urllib.parse import unquote


ROOT = Path(__file__).resolve().parents[1]
DOCS = ROOT / "docs" / "requirements"
PARENTS = {
    "NEED": None,
    "SYS": "NEED",
    "CORE": "SYS",
    "EDIT": "SYS",
    "RUN": "SYS",
    "RENDER": "SYS",
    "DATA": "SYS",
}
UID = r"(?:" + "|".join(PARENTS) + r")-\d{3,}"
PROPOSAL = r"A\d{2,}"
TEST = re.compile(r"#\[test\]\s*(?:#\[[^\n]*\]\s*)*(?:async\s+)?fn\s+(\w+)\b")
DECLARATION = re.compile(r"\b(?:fn|struct|enum|trait|type|mod|const(?!\s+fn\b)|static)\s+(\w+)\b")
FIELD = re.compile(r"^\s*(?:pub(?:\([^)]*\))?\s+)?(\w+)\s*:(?!:)", re.M)


@cache
def symbols(path):
    text = path.read_text(encoding="utf-8")
    names = set(DECLARATION.findall(text)) | set(FIELD.findall(text))
    return names, set(TEST.findall(text))


@cache
def check_reference(reference, test):
    filename, _, name = reference.partition("#")
    path = (ROOT / filename).resolve()
    if not path.is_relative_to(ROOT) or not path.is_file() or Path(filename).is_absolute():
        return "missing or invalid repository path"
    if test and name not in symbols(path)[1]:
        return "missing #[test] function"
    if "#" in reference and name not in symbols(path)[0]:
        return "missing source symbol"
    return None


def check_documents(errors):
    records = {}
    documents = set()
    sources, tests = set(), set()
    with_tests = Counter()
    for path in sorted(DOCS.glob("*.sdoc")):
        text = path.read_text(encoding="utf-8")
        prefix = re.search(r"^PREFIX: (\w+)-$", text, re.M)
        if not prefix or prefix[1] not in PARENTS:
            errors.append(f"{path.name} has an unknown document prefix")
            continue
        level = prefix[1]
        if level in documents:
            errors.append(f"{path.name} duplicate document prefix {level}")
        documents.add(level)
        for match in re.finditer(r"^\[REQUIREMENT\]\n(.*?)(?=^\[|\Z)", text, re.M | re.S):
            block = match[1]
            ids = re.findall(r"^UID: (.*)$", block, re.M)
            if len(ids) != 1 or not re.fullmatch(level + r"-\d{3,}", ids[0]):
                line = text.count("\n", 0, match.start()) + 1
                errors.append(f"{path.name}:{line} expected one {level} UID")
                continue
            uid = ids[0]
            if uid in records:
                errors.append(f"{path.name} duplicate {uid}")
                continue
            for label, pattern in (
                ("status", r"STATUS: (?:Draft|Approved)"),
                ("title", r"TITLE: \S.*"),
                ("statement", r"STATEMENT: .+ shall .+\."),
                ("check", r"\*\*Check\*\* +\S.*\."),
            ):
                if len(re.findall("^" + pattern + "$", block, re.M)) != 1:
                    errors.append(f"{uid} missing or invalid {label}")

            parents = re.findall(r"^- TYPE: Parent\n  VALUE: (\S+)$", block, re.M)
            if len(set(parents)) != len(parents) or len(parents) != block.count("- TYPE: "):
                errors.append(f"{uid} duplicate or malformed parent relation")
            records[uid] = parents

            for label, group, is_test in (("Source", sources, False), ("Related tests", tests, True)):
                rows = re.findall(r"^\*\*" + label + r"\*\*(.*)$", block, re.M)
                if not rows and is_test:
                    continue
                if len(rows) != 1 or not re.fullmatch(r" +`[^\s`]+`(?:, `[^\s`]+`)*", rows[0]):
                    errors.append(f"{uid} missing or malformed {label} list")
                    continue
                refs = re.findall(r"`([^`]+)`", rows[0])
                if len(set(refs)) != len(refs):
                    errors.append(f"{uid} duplicate {label} reference")
                if is_test:
                    with_tests[level] += 1
                for ref in refs:
                    problem = check_reference(ref, is_test)
                    if problem:
                        errors.append(f"{uid} {problem} in {ref}")
                    group.add(ref)

    children = {p for parents in records.values() for p in parents}
    for uid, parents in records.items():
        level = uid.split("-")[0]
        required = PARENTS[level]
        if required and not parents:
            errors.append(f"{uid} needs a {required} parent")
        for parent in parents:
            if parent not in records or parent.split("-")[0] != required:
                errors.append(f"{uid} invalid parent {parent}")
        if level in PARENTS.values() and uid not in children:
            errors.append(f"{uid} has no children")
    counts = Counter(uid.split("-")[0] for uid in records)
    for level in PARENTS:
        if not counts[level]:
            errors.append(f"missing {level} requirements")
        print(f"{level:6}  {counts[level]:4} entries  {with_tests[level]:4} with related tests")
    files = {ref.split("#")[0] for ref in sources}
    links = sum(len(parents) for parents in records.values())
    print(f"{len(records)} entries, {links} parent links, {len(files)} source files, "
          f"{len(tests)} distinct test links")
    return records, tests


def check_guides(records, errors):
    approvals = (DOCS / "approvals.md").read_text(encoding="utf-8")
    proposals = []
    for section in re.split(r"^## ", approvals, flags=re.M):
        match = re.match(r"(" + PROPOSAL + r")\b", section)
        if not match:
            continue
        proposal = match[1]
        proposals.append(proposal)
        if not re.search(r"\b" + UID + r"\b", section):
            errors.append(f"{proposal} missing affected requirement")
        for label in ("Recommendation", "Acceptance check"):
            if not re.search(r"^\*\*" + label + r"\.\*\* \S", section, re.M):
                errors.append(f"{proposal} missing {label}")
    if not proposals or len(set(proposals)) != len(proposals):
        errors.append("missing or duplicate approval IDs")
    known = set(records) | set(proposals)
    for path in sorted(DOCS.iterdir()):
        if path.suffix not in (".md", ".sdoc"):
            continue
        text = path.read_text(encoding="utf-8")
        referenced = set(re.findall(r"\b(?:" + UID + "|" + PROPOSAL + r")\b", text))
        for uid in sorted(referenced - known):
            errors.append(f"{path.name} refers to unknown {uid}")
        for url in re.findall(r"\]\(([^)]+)\)", text):
            if "://" in url:
                continue
            file, _, anchor = unquote(url).partition("#")
            target = (path.parent / file).resolve() if file else path
            if not target.is_relative_to(ROOT) or not target.exists():
                errors.append(f"{path.name} broken link {url}")
            elif anchor and target.suffix == ".md":
                headings = re.findall(r"^#+ (.+)$", target.read_text(encoding="utf-8"), re.M)
                slugs = {re.sub(r"[^\w -]", "", h.lower()).replace(" ", "-") for h in headings}
                if anchor not in slugs:
                    errors.append(f"{path.name} missing heading {url}")
    print(f"{len(proposals)} proposals for review")


def check_baselines(errors):
    # A frozen document can legitimately refer to code that has since moved.
    # Compare its bytes with the snapshot, independently of the working copy.
    for folder in sorted((DOCS / "baselines").glob("*")):
        if not folder.is_dir():
            continue
        manifest = folder / "SHA256SUMS"
        names = sorted(p.name for p in folder.iterdir() if p.suffix in {".md", ".sdoc"})
        sums = b"".join(
            f"{sha256((folder / name).read_bytes()).hexdigest()}  {name}\n".encode()
            for name in names
        )
        if not names or not manifest.is_file() or sums != manifest.read_bytes():
            errors.append(f"Baseline {folder.name} does not match {manifest.relative_to(ROOT)}")
        else:
            print(f"Baseline {folder.name} verified against {len(names)} checksums")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--unlinked", action="store_true", help="list unreferenced Rust tests")
    args = parser.parse_args()
    errors = []
    records, tests = check_documents(errors)
    check_guides(records, errors)
    check_baselines(errors)
    if args.unlinked:
        for path in sorted((ROOT / "crates").rglob("*.rs")):
            for name in sorted(symbols(path)[1]):
                ref = f"{path.relative_to(ROOT).as_posix()}#{name}"
                if ref not in tests:
                    print(ref)
    for error in errors:
        print(error, file=sys.stderr)
    return int(bool(errors))


if __name__ == "__main__":
    sys.exit(main())
