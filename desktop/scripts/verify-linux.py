#!/usr/bin/env python3
"""Exercise the installed binary using real WebKitGTK and ALSA's null PCM."""
import json, os, pathlib, subprocess, tempfile
out=pathlib.Path(__file__).resolve().parents[1]/'artifacts';out.mkdir(exist_ok=True)
with tempfile.TemporaryDirectory(prefix='luma-linux-qa-') as directory:
    temp=pathlib.Path(directory);profile=temp/'profile';profile.mkdir()
    tracks=[]
    for ext,codec in [('flac','flac'),('m4a','alac')]:
        track=temp/f'tone.{ext}'
        subprocess.run(['ffmpeg','-v','error','-f','lavfi','-i','sine=frequency=997:sample_rate=96000:duration=8','-ac','2','-c:a',codec,'-sample_fmt','s32' if ext=='flac' else 's32p',str(track)],check=True)
        tracks.append(str(track))
    (profile/'test-import.json').write_text(json.dumps(tracks))
    config=temp/'alsa.conf';config.write_text('pcm.!default { type null }\n')
    env=dict(os.environ,ALSA_CONFIG_PATH=str(config),WEBKIT_DISABLE_COMPOSITING_MODE='1')
    subprocess.run(['/usr/bin/luma','--verify-package',str(temp/'package')],env=env,check=True,timeout=30)
    package=json.loads((temp/'package/verification.json').read_text());assert package['verified'] and package['version']=='1.1.0'
    subprocess.run(['dbus-run-session','--','xvfb-run','-a','/usr/bin/luma','--self-test-profile',str(profile)],env=env,check=True,timeout=100)
    report=json.loads((profile/'ui-smoke-report.json').read_text())
    (out/'LINUX-VERIFICATION.json').write_text(json.dumps(report,indent=2,ensure_ascii=False)+'\n')
    assert report['ok'],report
    report['installedDeb']=True;report['package']=package;report['hardwareDACVerified']=False
    (out/'LINUX-VERIFICATION.json').write_text(json.dumps(report,indent=2,ensure_ascii=False)+'\n')
    print(json.dumps(report,ensure_ascii=False))
