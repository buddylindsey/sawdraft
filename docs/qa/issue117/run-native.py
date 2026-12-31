import os, subprocess
from pathlib import Path
r=Path('/tmp/issue117-implementer'); env=os.environ.copy();env['DISPLAY']=':'+ (r/'display').read_text().strip();env.pop('WAYLAND_DISPLAY',None);env['WINIT_UNIX_BACKEND']='x11'
for k in ['HOME','XDG_CONFIG_HOME','XDG_DATA_HOME','XDG_STATE_HOME']:
 p=r/'prefs'/k;p.mkdir(parents=True,exist_ok=True);env[k]=str(p)
for w,h in [(1000,700),(1600,1000)]:
 out=r/f'native-{w}';out.mkdir(exist_ok=True)
 with (r/f'native-{w}.log').open('w') as f:
  result=subprocess.run([str(Path(os.environ['CARGO_TARGET_DIR'])/'debug/examples/issue117_native_audit'),str(w),str(h),str(out)],env=env,stdout=f,stderr=subprocess.STDOUT,timeout=45)
 print(w,result.returncode,flush=True)
 if result.returncode: raise SystemExit(result.returncode)
