from pathlib import Path
import subprocess as s, time, hashlib, json
r=Path('/projects')/('Long project location '+'nested '*20)
r.mkdir(exist_ok=True)
p=r/('My House '+'descriptive '*10+'.cabinet')
p.write_bytes(Path('/projects/My House.cabinet').read_bytes())
Path('/evidence/long-path.txt').write_text(str(p)+'\n')
before=hashlib.sha256(p.read_bytes()).hexdigest()
s.run(['pkill','-x','sawdraft'])
s.run(['gio','launch','/usr/share/applications/io.github.buddylindsey.sawdraft.desktop',str(p)],check=True)
time.sleep(2)
w=s.check_output(['xdotool','search','--name','^SawDraft$'],text=True).splitlines()[0]
for width,height in [(1000,700),(1600,1000)]:
 s.run(['xdotool','windowsize',w,str(width),str(height),'windowraise',w,'windowfocus',w],check=True);time.sleep(1)
 s.run(['xdotool','mousemove','190' if width==1000 else '215','35','click','1']);time.sleep(.5)
 s.run(['import','-window',w,f'/evidence/long-menu-{width}.png'],check=True,timeout=5)
 s.run(['xdotool','key','Escape']);time.sleep(.3)
assert hashlib.sha256(p.read_bytes()).hexdigest()==before
Path('/evidence/long-result.txt').write_text(f'PASS: {len(str(p))}-character path; source bytes unchanged {before}\n')
