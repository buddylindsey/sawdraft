from pathlib import Path
import hashlib,json,re
r=Path('/evidence')
phases=[(r/f'phase-{p}.txt').read_text() for p in ['before','installed','after-native','removed']]
expected={m[1]:m[0] for m in re.findall(r'^([0-9a-f]{64})  (/projects/.*)$',phases[0],re.M)}
for name,content in zip(['before','installed','after-native','removed'],phases):
 assert 'JSON default: org.xfce.mousepad.desktop' in content,name
 assert 'ca0300d243e81d66dfbc662e7f8b72650b12a6526b1d1535c79a23a5fa491c87  /root/.config/mimeapps.list' in content,name
 for p,h in expected.items():assert f'{h}  {p}' in content,(name,p)
for p,h in expected.items():assert hashlib.sha256(Path(p).read_bytes()).hexdigest()==h,p
assert not Path('/projects/missing.cabinet').exists()
a=json.loads(Path('/projects/My House.cabinet').read_text());b=json.loads(Path('/projects/separate.cabinet').read_text())
assert a['rooms']==b['rooms']
assert a['rooms'][0]['runs'][0]['cabinets'][0]['width']=='42 in'
assert not Path('/usr/bin/sawdraft').exists()
assert not Path('/usr/share/applications/io.github.buddylindsey.sawdraft.desktop').exists()
assert not Path('/usr/share/mime/packages/io.github.buddylindsey.sawdraft.xml').exists()
print('PASS: all five original files byte-identical in all four phases; JSON default and association file unchanged; missing file absent; separate copy preserves design; installed executable/desktop/MIME package removed.')
print('Original project ID:',a['id'],'Copy project ID:',b['id'])
