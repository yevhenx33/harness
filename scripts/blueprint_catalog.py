#!/usr/bin/env python3
"""Track the independently owned blueprint library without copying its content."""
import argparse
from datetime import date, datetime
import hashlib
from html import escape
import json
from pathlib import Path, PurePosixPath
import re
import subprocess
import sys
from urllib.parse import quote
from zoneinfo import ZoneInfo

ROOT = Path(__file__).resolve().parents[1]
DIRECTORY = ROOT / 'docs' / 'blueprints'
SOURCE_URL = 'https://github.com/yevhenx33/blueprints'
HEADER = '''# Blueprint catalog

Harness tracks the complete source inventory; the separate blueprint repository
owns the documents. This catalog includes Markdown under `blueprints/` and
`patterns/`, recursively, except directory README files. Templates, source
indexes, and decision records are supporting material, not blueprint entries.
Distinct paths remain distinct even when titles match.

Search descriptions first, then use [blueprint-methods](../../skills/blueprint-methods/SKILL.md)
to inspect the relevant source sections and their assumptions. A description
is a previously published excerpt from an unchanged document. Metadata-only
rows link directly to the source for new or changed material.

The [manifest](catalog.json) records paths, titles and SHA-256 digests. Links
pin the reviewed source revision. See [verification](../verification.md) for
source audits and refresh instructions. Offline checks cover the retained
snapshot only. Edit the generator to change this header.
'''


def git(source, *args):
    return subprocess.check_output(['git', '-C', str(source), *args], timeout=10).decode().strip('\n')


def outside_fences(text):
    """Keep fence state across the entire document, before section selection."""
    lines, marker, length = [], '', 0
    for line in text.splitlines():
        fence = re.match(r'^ {0,3}(`{3,}|~{3,})(.*)$', line)
        if fence:
            run, rest = fence.groups()
            if not marker:
                marker, length = run[0], len(run)
            elif run[0] == marker and len(run) >= length and not rest.strip():
                marker, length = '', 0
            continue
        if not marker:
            lines.append(line)
    return '\n'.join(lines)


def excerpt(text, headings, limit):
    """Select bounded prose from a source section, without inventing a summary."""
    sections = re.split(r'(?m)^#{2,3} +', text)[1:]
    for heading in headings:
        for section in sections:
            title, _, content = section.partition('\n')
            if heading not in title.lower():
                continue
            prose, prefix = [], ''
            for line in content.splitlines():
                if line.startswith('#') or line.startswith('|'):
                    continue
                if re.fullmatch(r'\s*[-*_]{3,}\s*', line):
                    continue
                if not line.strip():
                    if prose:
                        break
                    continue
                if not prose and line.rstrip().endswith(':'):
                    plain = re.sub(r'[*_`]', '', line).lower().lstrip()
                    if plain.startswith(('do not', 'avoid', 'never')):
                        prefix = line.strip()
                    continue
                if prose and re.match(r'^\s*(?:[-*]|\d+\.)\s+', line):
                    break
                line = re.sub(r'^\s*(?:[-*>]|\d+\.)\s+', '', line)
                prose.append(line.strip())
            result = ' '.join(([prefix] if prefix else []) + prose)
            if prose:
                if len(result) > limit:
                    result = result[:limit].rsplit(' ', 1)[0] + '…'
                return result
    return 'Not specified in a matching source section; inspect the document.'


def descriptions(text):
    text = outside_fences(text)
    intro = next((line[2:].strip() for line in text.splitlines() if line.startswith("> ")), "")
    if len(intro) > 240:
        intro = intro[:240].rsplit(' ', 1)[0] + '…'
    use_when = excerpt(text, ('use when', 'problem shape', 'problem statement', 'context path trigger'), 180)
    if use_when.startswith('Not specified') and intro:
        use_when = intro if len(intro) <= 180 else intro[:180].rsplit(' ', 1)[0] + '…'
    return dict(
        use_when=use_when,
        mechanism=intro or excerpt(text, ('core principles', 'design principles', 'pattern', 'architecture', 'operating model', 'core components'), 240),
        boundary=excerpt(text, ('evidence qualification', 'guardrails', 'anti-pattern', 'failure mode', 'constraint', 'risks'), 180),
    )


DESCRIPTION_FIELDS = ("use_when", "mechanism", "boundary")
METADATA_ONLY = dict(use_when="Metadata only", mechanism="See linked source", boundary="See linked source")


def published_descriptions():
    return set((DIRECTORY / "published.sha256").read_text().splitlines())


def public_entry(entry, published):
    fields = [entry[key] for key in ("path", "sha256", *DESCRIPTION_FIELDS)]
    encoded = json.dumps(fields, ensure_ascii=False, separators=(",", ":")).encode()
    if hashlib.sha256(encoded).hexdigest() in published:
        return entry
    return entry | METADATA_ONLY


def snapshot(source, *, reviewed_blobs=None, published=None):
    revision = git(source, 'rev-parse', 'HEAD')
    if git(source, 'remote', 'get-url', 'origin').removesuffix('.git') != SOURCE_URL:
        raise ValueError('source origin does not match the owning blueprint repository')
    tracked = set(git(source, 'ls-files', '-z', '--', 'blueprints', 'patterns').split('\0'))
    changed = set(git(source, 'diff', '--name-only', '-z', 'HEAD', '--', 'blueprints', 'patterns').split('\0'))
    entries = []
    for kind in ('blueprints', 'patterns'):
        if not (source / kind).is_dir():
            raise ValueError(f'missing source directory: {kind}')
        for path in sorted((source / kind).rglob('*.md')):
            if path.name.lower() == 'readme.md':
                continue
            if path.is_symlink():
                raise ValueError(f'symlinked source document: {path}')
            raw = path.read_bytes()
            if reviewed_blobs is not None:
                expected = reviewed_blobs.get(path.relative_to(source).as_posix())
                if hashlib.sha1(b"blob %d\0" % len(raw) + raw).hexdigest() != expected:
                    raise ValueError("source inventory or bytes differ from reviewed commit")
            text = raw.decode()
            title = next((line[2:] for line in text.splitlines() if line.startswith('# ')), '')
            relative = path.relative_to(source).as_posix()
            state = 'untracked' if relative not in tracked else 'modified' if relative in changed else 'committed'
            entries.append(dict(path=relative, title=title, kind=kind, state=state,
                                sha256=hashlib.sha256(raw).hexdigest(), **descriptions(text)))
            if published is not None:
                entries[-1] = public_entry(entries[-1], published)
    return dict(version=2, source_url=SOURCE_URL, source_commit=revision, entries=entries)


def reviewed_snapshot(source, revision):
    """Require operator review and exact Git blob identity before writing excerpts."""
    if not revision or revision != git(source, "rev-parse", "HEAD"):
        raise ValueError("refresh requires --reviewed-public-commit matching HEAD")
    tree = git(source, "ls-tree", "-rz", revision, "--", "blueprints", "patterns")
    blobs = {}
    for record in tree.split("\0"):
        if record:
            meta, path = record.split("\t", 1)
            if path.endswith(".md") and PurePosixPath(path).name.lower() != "readme.md":
                blobs[path] = meta.split()[-1]
    data = snapshot(source, reviewed_blobs=blobs, published=published_descriptions())
    if data["source_commit"] != revision or set(blobs) != {e["path"] for e in data["entries"]}:
        raise ValueError("source inventory differs from reviewed commit")
    if any(entry["state"] != "committed" for entry in data["entries"]):
        raise ValueError("source contains unpublished edits")
    return data


def validate(data):
    if data['version'] != 2 or data['source_url'] != SOURCE_URL or not re.fullmatch('[0-9a-f]{40}', data['source_commit']):
        raise ValueError('invalid catalog source identity')
    date.fromisoformat(data['captured_on'])
    paths = []
    for entry in data['entries']:
        path = PurePosixPath(entry['path'])
        if path.is_absolute() or '..' in path.parts or path.suffix != '.md' or path.parts[0] != entry['kind'] or entry['kind'] not in ('blueprints', 'patterns') or path.name.lower() == 'readme.md':
            raise ValueError('invalid catalog path or kind')
        if not entry['title'].strip() or entry['state'] not in ('committed', 'modified', 'untracked') or not re.fullmatch('[0-9a-f]{64}', entry['sha256']):
            raise ValueError('invalid catalog entry')
        for field, limit in (('use_when', 181), ('mechanism', 241), ('boundary', 181)):
            value = entry[field]
            if not isinstance(value, str) or not value.strip() or len(value) > limit or '\n' in value:
                raise ValueError('invalid catalog description')
        paths.append(entry['path'])
    if not paths or len(paths) != len(set(paths)):
        raise ValueError('empty inventory or duplicate source path')


def description_cell(value):
    # Excerpts are text, not links/HTML relative to this generated document.
    return escape(value).translate(str.maketrans({'[': '&#91;', ']': '&#93;',
                                                '|': '&#124;', '`': '&#96;'}))


def render(data):
    lines = [HEADER.rstrip(), f"\nCaptured {data['captured_on']} at source commit `{data['source_commit']}`: {len(data['entries'])} documents.\n", '| Blueprint | Use when | Mechanism and main boundary | Source |', '|---|---|---|---|']
    for entry in data['entries']:
        title = entry['title'].replace('|', '\\|')
        if entry['state'] == 'committed':
            title = f"[{title}]({SOURCE_URL}/blob/{data['source_commit']}/{quote(entry['path'])})"
        use_when = description_cell(entry['use_when'])
        mechanism = description_cell(entry['mechanism'] + ' Boundary: ' + entry['boundary'])
        if entry["use_when"] == METADATA_ONLY["use_when"]:
            mechanism = METADATA_ONLY["mechanism"]
        lines.append(f"| {title} | {use_when} | {mechanism} | `{entry['path']}` ({entry['state']}) |")
    return '\n'.join(lines) + '\n'


def check(data, text, source=None, *, public=False):
    validate(data)
    published = published_descriptions() if public else None
    if public and any(public_entry(e, published) != e for e in data["entries"]):
        raise ValueError("unapproved catalog description")
    if source is None and any(entry["state"] != "committed" for entry in data["entries"]):
        raise ValueError("retained catalog contains unpublished edits")
    if text != render(data):
        raise ValueError('catalog differs from manifest; refresh it')
    if source is not None and {key: value for key, value in data.items() if key != 'captured_on'} != snapshot(source, published=published):
        raise ValueError('source inventory, content, or Git state changed; refresh the catalog')


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--source', type=Path, help='owning blueprint repository checkout')
    parser.add_argument('--refresh', action='store_true', help='update only the Harness manifest and catalog')
    parser.add_argument("--reviewed-public-commit", help="full public commit independently reviewed for export")
    args = parser.parse_args()
    try:
        if args.refresh:
            if args.source is None:
                raise ValueError('--refresh requires --source')
            data = reviewed_snapshot(args.source, args.reviewed_public_commit)
            data['captured_on'] = datetime.now(ZoneInfo('Europe/Warsaw')).date().isoformat()
            validate(data)
            check(data, render(data), args.source, public=True)
            DIRECTORY.mkdir(parents=True, exist_ok=True)
            encoded = ',\n'.join(json.dumps(entry, ensure_ascii=False) for entry in data['entries'])
            metadata = json.dumps({key: value for key, value in data.items() if key != 'entries'}, indent=2)[:-2]
            (DIRECTORY / 'catalog.json').write_text(metadata + ',\n  "entries": [\n' + encoded + '\n  ]\n}\n')
            (DIRECTORY / 'README.md').write_text(render(data))
        data = json.loads((DIRECTORY / 'catalog.json').read_text())
        check(data, (DIRECTORY / 'README.md').read_text(), args.source, public=True)
    except (ValueError, KeyError, TypeError, IndexError, OSError, subprocess.SubprocessError) as error:
        print(f'blueprint-catalog: failed ({error})', file=sys.stderr)
        return 1
    print(f"blueprint-catalog: ok ({len(data['entries'])} documents; " + ('source parity checked)' if args.source else 'manifest and rendering checked; source freshness unchecked)'))
    return 0


if __name__ == '__main__':
    raise SystemExit(main())
