#!/usr/bin/env python3
"""Build an actual Debian package for Mint 22 / Ubuntu 24.04 amd64."""
import hashlib, json, os, pathlib, shutil, subprocess
root=pathlib.Path(__file__).resolve().parents[1]
version=json.loads((root/'package.json').read_text())['version']
stage=root/'.build-tools/linux-deb'
if stage.exists():
    # Only this script-owned staging directory may be replaced.
    assert stage.resolve().parent == (root/'.build-tools').resolve()
    shutil.rmtree(stage)
def put(source,target,mode=0o644):
    dest=stage/target;dest.parent.mkdir(parents=True,exist_ok=True);shutil.copyfile(source,dest);dest.chmod(mode)
put(root/'src-tauri/target/release/luma-rust','usr/bin/luma',0o755)
put(root/'build/icon.png','usr/share/icons/hicolor/256x256/apps/luma.png')
put(root/'LICENSE','usr/share/doc/luma/copyright')
put(root/'LINUX-MINT.md','usr/share/doc/luma/LINUX-MINT.md')
(stage/'usr/share/applications').mkdir(parents=True)
(stage/'usr/share/applications/luma.desktop').write_text('[Desktop Entry]\nType=Application\nName=Luma\nComment=Music player with USB DAC and ALSA Purist mode\nExec=luma\nIcon=luma\nTerminal=false\nCategories=AudioVideo;Audio;Player;\nStartupWMClass=Luma\n')
(stage/'DEBIAN').mkdir()
(stage/'DEBIAN/control').write_text(f'''Package: luma
Version: {version}
Section: sound
Priority: optional
Architecture: amd64
Maintainer: Luma contributors <noreply@users.noreply.github.com>
Depends: libc6 (>= 2.39), libgcc-s1, libstdc++6, libasound2t64 | libasound2, libasound2-plugins, libgtk-3-0t64 | libgtk-3-0, libwebkit2gtk-4.1-0, libayatana-appindicator3-1, libdbus-1-3, ffmpeg, yt-dlp, libsecret-tools, xdg-utils
Homepage: https://github.com/hoangquann147/luma-music
Installed-Size: {sum(p.stat().st_size for p in stage.rglob('*') if p.is_file())//1024}
Description: Luma music player for Linux Mint 22 Cinnamon
 Native Rust playback, FLAC/ALAC, USB DAC selection and direct ALSA Purist PCM.
''')
out=root/'artifacts';out.mkdir(exist_ok=True)
deb=out/f'luma_{version}_mint22_amd64.deb'
subprocess.run(['dpkg-deb','--root-owner-group','--build',str(stage),str(deb)],check=True)
(out/'SHA256SUMS.txt').write_text(hashlib.sha256(deb.read_bytes()).hexdigest()+'  '+deb.name+'\n')
print(deb)
