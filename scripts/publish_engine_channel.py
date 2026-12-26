#!/usr/bin/env python3
"""Promote an already uploaded engine manifest to a channel with SHA-256 guards."""
import argparse
import hashlib
import json
import os
from pathlib import Path, PurePosixPath
import tempfile


def sha(data):
    return hashlib.sha256(data).hexdigest()


def promote(root, manifest, channel, expected=None, legacy_expected=None):
    root = Path(root).resolve(strict=True)
    data = Path(manifest).read_bytes()
    candidate = json.loads(data)
    release = candidate['release']
    if candidate.get('schema_version') != 1 or channel not in ('legacy', 'test', 'prod', 'new-game'):
        raise ValueError('Select a supported channel and a v1 manifest')
    if release is None:
        if channel != 'prod':
            raise ValueError('Only Prod may publish an empty channel')
    else:
        entries = release.get('entrypoints', {})
        if not entries or not release['files']:
            raise ValueError('Missing engine payload or entrypoints')
        if channel != 'new-game':
            names = ('shadow-game', 'shadow-game.exe', 'opensc-engine', 'opensc-engine.exe') if channel == 'legacy' else ('zero-mandate', 'zero-mandate.exe')
            for platform, entry in entries.items():
                if PurePosixPath(entry).name not in names or not any(
                        item.get('path') == entry and item.get('platform') == platform and item.get('executable')
                        for item in release['files']):
                    raise ValueError('Missing entrypoint or wrong product for channel')
    seen = set()
    for item in release['files'] if release else []:
        url = item['url']
        path = PurePosixPath(url)
        if (path.is_absolute() or '..' in path.parts or '\\' in url or '%' in url
                or not path.parts or path.parts[0] != 'releases' or url in seen):
            raise ValueError('Invalid release payload path')
        seen.add(url)
        payload = root.joinpath(*path.parts)
        if payload.is_symlink() or not payload.resolve().is_relative_to(root):
            raise ValueError('Release payload leaves the public directory')
        with payload.open('rb') as stream:
            digest = hashlib.file_digest(stream, 'sha256').hexdigest()
        if payload.stat().st_size != item['size'] or digest != item['sha256']:
            raise ValueError('Release payload is missing or changed')
    pointers = [(root / f'manifest-{channel}-v1.json', expected)]
    # The original client alias must always stay with OpenSC.
    if channel == 'legacy':
        pointers.append((root / 'manifest-v1.json', legacy_expected))
    for path, guard in pointers:
        actual = sha(path.read_bytes()) if path.exists() else None
        if actual != guard:
            raise ValueError('Channel changed; inspect it before retrying: ' + path.name)
    for path, _ in pointers:
        with tempfile.NamedTemporaryFile(dir=root, prefix='.channel-', delete=False) as stream:
            temporary = Path(stream.name)
            try:
                stream.write(data)
                stream.flush()
                os.fsync(stream.fileno())
                stream.close()
                temporary.chmod(0o644)
                os.replace(temporary, path)
            finally:
                temporary.unlink(missing_ok=True)
    return {'channel': channel, 'version': release and release['version'], 'sha256': sha(data)}


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--updates-root', type=Path, required=True)
    parser.add_argument('--manifest', type=Path, required=True)
    parser.add_argument('--channel', choices=['legacy', 'test', 'prod', 'new-game'], required=True)
    parser.add_argument('--expected-sha256', help='Required when the channel already exists')
    parser.add_argument('--legacy-expected-sha256', help='Required for the existing OpenSC client alias')
    args = parser.parse_args()
    print(json.dumps(promote(args.updates_root, args.manifest, args.channel,
                             args.expected_sha256, args.legacy_expected_sha256)))
