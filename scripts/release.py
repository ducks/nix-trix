#!/usr/bin/env python3
"""Local release preparation only. No commits, tags, uploads or deployment."""
import argparse
import hashlib
import json
from pathlib import Path
import shutil
import subprocess
import tarfile
import tomllib

ROOT=Path(__file__).resolve().parents[1]


def main():
    p=argparse.ArgumentParser(description=__doc__);p.add_argument('command',choices=['check','prepare','clean']);a=p.parse_args()
    if a.command=='clean':
        target=ROOT/'target'
        if target.is_symlink():raise SystemExit('Refusing symlink target')
        if target.exists():
            if not (target/'CACHEDIR.TAG').exists():raise SystemExit('Unrecognized target directory')
            shutil.rmtree(target)
        return
    meta=tomllib.loads((ROOT/'Cargo.toml').read_text());version=meta['package']['version']
    binary=ROOT/'target/release/nix-trix'
    actual=subprocess.check_output([str(binary),'--version'],text=True).strip()
    if actual!='nix-trix '+version:raise SystemExit('Version mismatch')
    for file in ['README.md','LICENSE','CHANGELOG.md','flake.lock','Cargo.lock','docs/OPERATIONS.md']:
        if not (ROOT/file).is_file():raise SystemExit('Missing '+file)
    if version not in (ROOT/'CHANGELOG.md').read_text():raise SystemExit('Missing version notes')
    if a.command=='check':print('Release metadata and executable version checked');return
    dist=ROOT/'dist'
    if dist.is_symlink():raise SystemExit('Refusing symlink dist')
    dist.mkdir(exist_ok=True)
    archive=dist/('nix-trix-'+version+'-linux.tar.gz')
    if archive.exists():raise SystemExit('Archive already exists; preserve it and choose a new version')
    with tarfile.open(archive,'w:gz') as tar:
        tar.add(binary,arcname='nix-trix')
        for file in ['trix','config/site.toml','docs','README.md','LICENSE','CHANGELOG.md']:
            tar.add(ROOT/file,arcname=file)
    with tarfile.open(archive) as tar:
        if 'nix-trix' not in tar.getnames():raise SystemExit('Bad archive')
    sha=hashlib.sha256(archive.read_bytes()).hexdigest()
    archive.with_suffix(archive.suffix+'.sha256').write_text(sha+'  '+archive.name+'\n')
    revision=subprocess.run(['git','rev-parse','HEAD'],cwd=ROOT,text=True,capture_output=True)
    (dist/'manifest.json').write_text(json.dumps({'version':version,'sha256':sha,'revision':revision.stdout.strip() or 'uncommitted','publication':'not performed'},indent=2))
    print(archive)


if __name__=='__main__':main()
