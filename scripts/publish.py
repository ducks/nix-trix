#!/usr/bin/env python3
"""Promote an approved, independently edited candidate into the LOCAL Git tree."""
import argparse
import json
import os
from pathlib import Path
import shutil
import sqlite3
import subprocess
import tempfile
import tomllib


def main():
    p=argparse.ArgumentParser(description=__doc__)
    p.add_argument('candidate',type=int);p.add_argument('staging',type=Path)
    p.add_argument('--site',default='config/site.toml');p.add_argument('--binary',default='target/debug/nix-trix')
    args=p.parse_args();site=tomllib.loads(Path(args.site).read_text())
    c=sqlite3.connect(site['database']);row=c.execute('SELECT status,url FROM candidates WHERE id=?',(args.candidate,)).fetchone()
    if not row or row[0]!='approved':raise SystemExit('Candidate must be explicitly approved first')
    source=args.staging.resolve(strict=True)
    if args.staging.is_symlink():raise SystemExit('Refusing symlink staging directory')
    meta=tomllib.loads((source/'metadata.toml').read_text())
    if row[1] not in meta['source_urls']:raise SystemExit('Candidate source URL must appear in public attribution')
    files=['metadata.toml','README.md',meta['example']]+([meta['test']] if meta.get('test') else [])
    for name in files:
        if Path(name).name!=name or (source/name).is_symlink():raise SystemExit('Unsafe recipe file')
    root=Path(site['content']).resolve(strict=True);slug=meta['slug']
    if not slug or any(ch not in 'abcdefghijklmnopqrstuvwxyz0123456789-' for ch in slug):raise SystemExit('Invalid slug')
    destination=root/slug
    if destination.exists():raise SystemExit('Recipe already exists; review manually instead of overwriting')
    with tempfile.TemporaryDirectory(prefix='nix-trix-editor-') as tmp:
        tmp=Path(tmp);collection=tmp/'trix';shutil.copytree(root,collection,symlinks=True)
        staged=collection/slug;staged.mkdir()
        for name in files:shutil.copyfile(source/name,staged/name)
        site['content']=str(collection)
        config=tmp/'site.toml';config.write_text('\n'.join(f'{key} = {json.dumps(value)}' for key,value in site.items()))
        subprocess.run([str(Path(args.binary).resolve()),'--config',str(config),'check-content'],check=True)
        # Preparation lives outside the content root so a concurrent server reload
        # never sees a half-written recipe. Rename is atomic on this filesystem.
        with tempfile.TemporaryDirectory(prefix='.nix-trix-publish-',dir=root.parent) as prepared:
            ready=Path(prepared)/slug;shutil.copytree(staged,ready)
            os.rename(ready,destination)
    with c:c.execute("UPDATE candidates SET status='published' WHERE id=?",(args.candidate,))
    c.close()
    print(f'Added {destination}. Review the Git diff, run checks and reindex. No commit, push or deployment occurred.')


if __name__=='__main__':main()
