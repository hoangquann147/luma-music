#!/usr/bin/env python3
"""Publish checked artifacts using release IDs returned by GitHub's REST API."""
import hashlib,json,os,pathlib,urllib.request,urllib.parse,urllib.error
repo=os.environ['GH_REPO'];token=os.environ['GH_TOKEN'];commit=os.environ['BUILD_COMMIT']
assert repo=='hoangquann147/luma-music'
def api(path,method='GET',data=None,binary=False):
    url=path if path.startswith('https://') else f'https://api.github.com/repos/{repo}/{path}'
    assert url.startswith(f'https://api.github.com/repos/{repo}/') or url.startswith(f'https://uploads.github.com/repos/{repo}/')
    payload=data if binary else json.dumps(data).encode() if data is not None else None
    request=urllib.request.Request(url,data=payload,method=method,headers={'Authorization':'Bearer '+token,'Accept':'application/vnd.github+json','X-GitHub-Api-Version':'2022-11-28','User-Agent':'Luma-release','Content-Type':'application/octet-stream' if binary else 'application/json'})
    try:
        with urllib.request.urlopen(request,timeout=120) as response:
            content=response.read();return json.loads(content) if content else None
    except urllib.error.HTTPError as error:
        print("GitHub API response:",error.code,error.read().decode());raise
report=json.loads(pathlib.Path('artifacts/LINUX-VERIFICATION.json').read_text())
assert report['ok'] and report['installedDeb'] and report['uninstall'] and report['profilePreserved']
assert report['errors']==[] and all(c['ok'] for c in report['checks'])
files=[pathlib.Path('artifacts')/name for name in ['luma_1.1.0_mint22_amd64.deb','SHA256SUMS.txt','LINUX-VERIFICATION.json','LINUX-MINT.md']]
digests={p.name:'sha256:'+hashlib.sha256(p.read_bytes()).hexdigest() for p in files}
assert files[1].read_text().split()[0]==digests[files[0].name].split(':')[1]
tag='linux-v1.1.0'
releases=api('releases?per_page=100')
release=next((r for r in releases if r['tag_name']==tag),None)
if release:
    assert release['target_commitish']==commit,'Release belongs to a different source commit'
else:
    release=api('releases','POST',{'tag_name':tag,'target_commitish':commit,'name':'Luma Linux 1.1.0 — Mint 22 Cinnamon','body':pathlib.Path('LINUX-MINT.md').read_text(),'draft':True,'prerelease':False,'make_latest':'false'})
print('Checking release ID',release['id'])
for p in files:
    asset=next((a for a in release.get('assets',[]) if a['name']==p.name),None)
    if asset:
        assert asset['digest']==digests[p.name],f'Existing asset mismatch: {p.name}'
    else:
        assert release['draft'],'Cannot add to an already published release'
        url=f'https://uploads.github.com/repos/{repo}/releases/{release["id"]}/assets?name={urllib.parse.quote(p.name)}'
        uploaded=api(url,'POST',p.read_bytes(),True)
        assert uploaded['digest']==digests[p.name],f'Upload digest mismatch: {p.name}'
verified=api(f'releases/{release["id"]}')
for name,digest in digests.items():assert next(a for a in verified['assets'] if a['name']==name)['digest']==digest
if verified['draft']:verified=api(f'releases/{release["id"]}','PATCH',{'draft':False,'make_latest':'false'})
assert not verified['draft'] and verified['tag_name']==tag
print(verified['html_url'])
