# SPDX-License-Identifier: MPL-2.0
"""Stage a Windows build from local inputs.

Supply the reviewed Windows media kit as an archive or a previously packaged
Rekala Studio distribution. Only the named independent tools, their sources and
notices are read. Never copy game data, preferences, test projects or caches.
"""
from __future__ import annotations

import argparse
import hashlib
import json
from pathlib import Path, PurePosixPath
import re
import shutil
import subprocess
import sys
import tarfile

# Isolated Python (-I) does not add the script directory to sys.path.
sys.path.insert(0, str(Path(__file__).resolve().parent))
from media_kit import install_media
import release_version

ROOT = Path(__file__).resolve().parents[1]
SKIP = {'__pycache__', '.git', '.cargo-ok', '.cargo_vcs_info.json', 'Thumbs.db'}


def require(condition, detail):
    if not condition:
        raise ValueError(detail)


def digest(path):
    with path.open('rb') as reader:
        return hashlib.file_digest(reader, 'sha256').hexdigest()


def copy(source, target):
    require(source.is_file() and not source.is_symlink(), f'Invalid input {source}')
    target.parent.mkdir(exist_ok=True, parents=True)
    shutil.copyfile(source, target)


def folder(source, target, *, skip=(), suffixes=None):
    require(source.is_dir() and not source.is_symlink(), f'Missing folder {source}')
    for path in sorted(source.rglob('*')):
        relative = path.relative_to(source)
        if SKIP.intersection(relative.parts) or set(skip).intersection(relative.parts):
            continue
        if path.is_dir() or path.suffix.lower() in {'.pyc', '.pyo', '.log'}:
            continue
        if suffixes and path.suffix.lower() not in suffixes:
            continue
        require(path.resolve().is_relative_to(source.resolve()), f'Outside source {path}')
        copy(path, target / relative)


def crate_notices(home, platform):
    cargo = subprocess.check_output(['cargo', 'metadata', '--format-version=1', '--locked', '--offline',
                                     '--filter-platform', platform, '--features', 'shader-tools'], cwd=ROOT)
    metadata = json.loads(cargo)
    # Both workspace crates use Rekala Studio's license. Still
    # collect notices for every external dependency, including local patches.
    members = set(metadata['workspace_members'])
    packages = sorted(metadata['packages'], key=lambda item: (item['name'], item['version']))
    target = home / 'ThirdParty/Rust'
    index = []
    for p in packages:
        if p['id'] in members and p.get('publish') == []:
            continue
        source = Path(p['manifest_path']).parent
        label = p['name']+'-'+p['version']
        license_id = p['license']
        require(license_id, f'Missing license metadata for {label}')
        index.append(f"{label}    {license_id}    {p.get('repository') or ''}")
        licenses = []
        for f in source.iterdir():
            if f.is_file() and re.match(r'(?i)^(licen[sc]e|notice|copying|copyright)(\b|[-_.])', f.name):
                copy(f, target/label/f.name)
                licenses.append(f.name)
        if p['name']=='epaint_default_fonts':
            folder(source/'fonts',target/label/'fonts',suffixes={'.txt'})
        if p['name']=='option-ext':
            folder(source,target/label/'source')
        if p['name']=='error-code':
            copy(source/'LICENSE', target/'BSL-1.0.txt')
        if p['name']=='windows-sys':
            copy(source/'license-apache-2.0', target/'Apache-2.0.txt')
        if p['name']=='cfg-if' and platform=='x86_64-unknown-linux-gnu':
            copy(source/'LICENSE-APACHE', target/'Apache-2.0.txt')
        require(licenses or 'Apache-2.0' in license_id or license_id=='BSL-1.0',
                f'Review the third-party notices for {label}')
    (target/'Crates.txt').write_text('\n'.join(index)+'\n', encoding='utf-8')
    require((target/'Apache-2.0.txt').is_file(), 'Missing Apache-2.0.txt')
    if any('BSL-1.0' in (p['license'] or '') for p in packages):
        require((target/'BSL-1.0.txt').is_file(), 'Missing BSL-1.0.txt')


def rust_notices(home):
    crate_notices(home, 'x86_64-pc-windows-msvc')
    folder(ROOT/'licenses',home/'ThirdParty')
    copy(ROOT/'tools/runtime_inputs.json',home/'ThirdParty/Python-inputs.json')
    copy(ROOT/'assets/PlusJakartaSans-OFL.txt',home/'ThirdParty/PlusJakartaSans-OFL.txt')
    for f in ['LICENCE-MIT.txt','LICENSE-LLVM.txt','LICENSE-MS.txt']:
        copy(ROOT/'.tools/dxc'/f,home/'ThirdParty/DXC'/f)
    (home/'ThirdParty/Notices.txt').write_text(
        """Rekala Studio   /   Third-party software

FFmpeg and ffprobe are independent command-line programs under GPL version
3 or later. Their licenses, complete corresponding source, build scripts,
and replacement instructions are in FFmpeg. This software is based in part
on the work of the Independent JPEG Group.

Rust dependencies, licenses and upstream locations     Rust/Crates.txt
Common Apache and Boost license texts                 Rust/
Local changes to egui-wgpu 0.37.0                     Development notes below
DXC, DXIL and LLVM                                    DXC/
lilToon reference shader                              lilToon.txt
Plus Jakarta Sans                                     PlusJakartaSans-OFL.txt
Python                                                ../Runtime/LICENSE.txt
Python downloads and SHA-256 checksums                 Python-inputs.json
The runtime omits development utilities, tests and the optional Pillow
ImageMath module pending a fix for GHSA-rr9w-vmjp-9cg9.
NumPy and Pillow                                      ../Runtime/Lib/site-packages/*dist-info/licenses/
ufbx                                                  ufbx-LICENSE.txt

This build uses a modified egui-wgpu renderer. It serializes surface
configuration against preview submissions, samples downscaled native
textures with a wider filter and adjusts dark glyph edge coverage.
""",encoding='utf-8')


def stage_source(home):
    """Ship a snapshot from a clean Git checkout, never from a recursive disk scan."""
    copy(ROOT / 'LICENSE', home / 'LICENSE')
    copy(ROOT / 'NOTICE.md', home / 'NOTICE.md')
    source = home / 'Source'
    source.mkdir()
    note = 'Rekala Studio is distributed under the Mozilla Public License 2.0. See LICENSE.\n'
    note += 'Upstream source: https://github.com/senacand/rekala-studio\n'
    archive = source / 'Rekala-Studio-Source.zip'
    if (ROOT / '.git').exists() and shutil.which('git'):
        status = subprocess.check_output(['git', 'status', '--porcelain', '--untracked-files=normal'], cwd=ROOT)
        if not status:
            commit = subprocess.check_output(['git', 'rev-parse', '--verify', 'HEAD'], cwd=ROOT, text=True).strip()
            require(re.fullmatch('[0-9a-f]{40,64}', commit), 'Unexpected Git revision')
            subprocess.run(['git', 'archive', '--format=zip', '--prefix=rekala-studio/',
                            '--output', str(archive), commit], cwd=ROOT, check=True)
            note += f'Source for this build: Rekala-Studio-Source.zip (Git {commit}).\n'
    if not archive.exists():
        print('Local build without a Git snapshot. Supply the matching source before distribution.')
        note += 'This local build has no Git snapshot. Its distributor must supply the matching source.\n'
    (source / 'Read me.txt').write_text(note, encoding='utf-8')


def stage_sdk(home, package):
    # Never take the SDK from an editor's Assets folder or include its example content.
    editor = ROOT/'sdk/unity/Editor'
    output = home/'SDK/Unity'
    allowed = set(['RekalaStudio.Creator.Editor.asmdef', 'StudioGlb.cs', 'StudioExporter.cs',
                   'MaterialArchive.cs', 'StudioExportWindow.cs'])
    for name in sorted(allowed):
        copy(editor/name, output/'Editor'/name)
    copy(editor.parent/'README.md', output/'README.md')
    folder(ROOT/'sdk/looks',home/'SDK/Rekala Look',suffixes={'.rekalalook'})
    if not package:
        return
    require(package.is_file() and package.stat().st_size < 2**20, 'Unexpected Unity package')
    records = {}
    with tarfile.open(package, 'r:gz') as archive:
        for member in archive:
            path = PurePosixPath(member.name)
            if member.isdir():
                require(re.fullmatch(r'[a-f0-9]{32}', str(path)), 'Unexpected Unity directory')
                continue
            require(member.isfile() and len(path.parts) == 2 and re.fullmatch(r'[a-f0-9]{32}', path.parts[0])
                    and path.name in ('asset','asset.meta','pathname') and member.size < 2**19,
                    'Unexpected file in Unity package')
            item=records.setdefault(path.parts[0],{})
            require(path.name not in item, 'Duplicate SDK package member')
            item[path.name] = archive.extractfile(member).read()
    for row in records.values():
        path=PurePosixPath(row['pathname'].decode('utf-8'))
        require(str(path.parent) == 'Assets/Rekala Studio Creator/Editor' and path.name in allowed, 'Unexpected asset')
        require(row['asset'] == (editor/path.name).read_bytes(), f'Rebuild the package to update {path.name}')
        allowed.remove(path.name)
    require(not allowed, 'Incomplete Unity package')
    copy(package, output/f'Rekala-Studio-Creator-{release_version.current()}.unitypackage')


# Ship the public host and templates. Tests and development helpers live
# alongside them in the checkout, so copying every .py would include those too.
RUNTIME_SCRIPTS = (
    'bridge/rekala_mcp.py',
    'Render/studio_extensions.py',
    'Render/studio_fbx.py',
    'Render/studio_geometry.py',
    'Render/studio_import.py',
    'Render/studio_values.py',
    'Render/templates/object_2d.py',
    'Render/templates/object_3d.py',
    'Render/templates/object_effect.py',
    'Render/templates/object_transition.py',
)


def stage_tools(home, *, legacy_bridge=True):
    source = ROOT / 'tools'
    target = home / 'Runtime/Tools'
    for name in RUNTIME_SCRIPTS:
        path = source / name
        require(path.resolve().is_relative_to(source.resolve()), f'Outside tools directory: {path}')
        copy(path, target / name)
    # Keep previously registered stdio commands working after an in-place
    # upgrade. Both filenames ship the same checked adapter, never a stale copy.
    if legacy_bridge:
        copy(source / 'bridge/rekala_mcp.py', target / 'bridge/mvstudio_mcp.py')
    copy(source / 'import_looks.py', target / 'Looks/import_looks.py')


def editor_resources(home, unity_package=None):
    folder(ROOT/'assets/gallery',home/'assets/gallery',suffixes={'.jpg','.png'})
    folder(ROOT/'skills/rekala-studio',home/'Skills/rekala-studio')
    folder(ROOT/'docs/guide',home/'Guide')
    for name in ['Rekala-Studio.png','Rekala-Studio-on-dark.png','PlusJakartaSans.ttf']:
        copy(ROOT/'assets'/name,home/'Guide'/name)
    stage_sdk(home,unity_package)


def stage(home, kit, unity_package=None):
    require(not home.exists(), f'Use a fresh build name. {home} exists.')
    release_version.plan(ROOT, 'none')
    release = ROOT/'target/release'
    home.mkdir(parents=True)
    copy(release/'rekala-studio.exe',home/'Rekala Studio.exe')
    python = ROOT/'tools/prepare_runtime.py'
    subprocess.run([sys.executable,'-I','-B',python,'--output',home/'Runtime'],check=True,timeout=120)
    subprocess.run([home/'Runtime/python.exe','-I','-B',python,'--verify',home/'Runtime'],check=True,timeout=45)
    stage_tools(home)
    shader = home/'Runtime/Tools/Looks'
    copy(release/'examples/validate_shader.exe',shader/'validate_shader.exe')
    for name in ['dxc.exe','dxcompiler.dll','dxil.dll']:
        copy(ROOT/'.tools/dxc/bin/x64'/name,shader/name)
    for name in ['vcruntime140.dll','vcruntime140_1.dll']:
        copy(home/'Runtime'/name,home/name)
    editor_resources(home, unity_package)
    install_media(kit, home)
    rust_notices(home)
    stage_source(home)
    for required in ['LICENSE', 'NOTICE.md', 'Source/Read me.txt', 'Rekala Studio.exe', 'Runtime/python.exe', 'Runtime/Tools/Render/studio_extensions.py',
                     'Runtime/Tools/bridge/rekala_mcp.py', 'Skills/rekala-studio/SKILL.md','Guide/index.html']:
        require((home/required).is_file(), f'Missing {required}')
    unexpected = [p for p in home.rglob('*') if p.name in ('UnityPlayer.dll','UnityCrashHandler64.exe')
                  or p.suffix.lower() in ('.rekala','.mvstudio','.pyc','.pdb','.log')]
    require(not unexpected, f'Unexpected runtime input {unexpected[:2]}')
    entries = [f'{digest(p)}  {p.relative_to(home).as_posix()}' for p in sorted(home.rglob('*')) if p.is_file()]
    (home/'SHA256SUMS.txt').write_text('\n'.join(entries)+'\n', encoding='utf-8')
    print(f'{len(entries)} files staged at {home}')


if __name__ == '__main__':
    parser=argparse.ArgumentParser()
    parser.add_argument('--media-kit', type=Path, default=ROOT/'.tools/media-kit.zip',
                        help='Verified Windows kit from tools/media_kit.py or matching portable ZIP')
    parser.add_argument('--name',default='Rekala Studio')
    parser.add_argument('--unity-package',type=Path,help='Optional reviewed Creator package, compared to the SDK source before inclusion')
    args=parser.parse_args()
    require(re.fullmatch(r'[a-zA-Z0-9][a-zA-Z0-9 ._-]{0,65}',args.name) and args.name==args.name.rstrip(' .'),
            'Choose a simple build name')
    if not args.media_kit.is_file():
        parser.error('Missing Windows media kit. See tools/media/README.md or pass --media-kit PATH.')
    stage((ROOT/'dist').resolve()/args.name, args.media_kit.resolve(strict=True),args.unity_package)
