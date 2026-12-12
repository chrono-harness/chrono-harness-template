import difflib, json, os, shutil, subprocess, sys, tempfile
from pathlib import Path
old,new,python,out = map(Path, sys.argv[1:5])
old,new,python,out = old.resolve(),new.resolve(),python.absolute(),out.absolute()
with tempfile.TemporaryDirectory() as tmp:
    base=Path(tmp).resolve()
    script=base/'observe_linux_link.py'
    (base/'link-observer').symlink_to(new.parent/'link-observer',target_is_directory=True)
    fake=base/'bin'
    fake.mkdir()
    (fake/'git').symlink_to(shutil.which('git'))
    mockgit=base/'mockgit'
    mockgit.mkdir()
    realgit=shutil.which('git')
    restricted=str(fake)
    tests=[
      ('missing two',[],{},None),('missing stage',['out'],{},None),
      ('missing git',['out','stage'],{'PATH':str(mockgit)},None),
      ('outside checkout',['out','stage'],{},'no-repo'),
      ('expected mismatch',['out','stage'],{'TEMPLATE_COMMIT':'f'*40},None),
      ('output exists',['out','stage'],{},'existing'),
      ('no config',['out','stage'],{},'no-config'),
      ('invalid config',['out','stage'],{},'{'),
      ('no tools',['out','stage'],{},'{}'),('empty tools',['out','stage'],{},'{"tools":[]}'),
      ('no environment',['out','stage'],{},'{"tools":[{"id":"verus"}]}'),
      ('missing pin',['out','stage'],{},'{"tools":[{"id":"verus","program":"/v"}],"environment":{"inputs":[]}}'),
      ('missing verus',['out','stage'],{'PATH':restricted},'registered'),
      ('original host',['out','stage'],{},'source')]
    working=base/'working'
    working.mkdir()
    config=working/'.chrono-harness/config-linux-x86_64.json'
    config.parent.mkdir()
    repo=new.parents[2]
    observations=[]
    for name,args,env,fixture in tests:
        options=dict(os.environ,LC_ALL='C',**env)
        if fixture != 'no-repo':
            options.update(GIT_DIR=subprocess.check_output([realgit,'-C',repo,'rev-parse','--absolute-git-dir'],text=True).strip(),GIT_WORK_TREE=str(repo))
        if fixture=='source':
            shutil.copyfile(repo/config.relative_to(working),config)
        elif fixture=='registered':
            config.write_text('{"tools":[{"id":"verus","program":"/v"}],"environment":{"inputs":[{"location":"/v","sha256":"x"}]}}')
        elif fixture and fixture.startswith('{'): config.write_text(fixture)
        elif config.exists():config.unlink()
        def observe(version):
            if (working/'out').exists():shutil.rmtree(working/'out')
            if fixture=='existing': (working/'out').mkdir()
            shutil.copyfile(version,script)
            p=subprocess.run([python,'-B',script,*args],cwd=working,env=options,capture_output=True)
            files={str(f.relative_to(working)):f.read_bytes().hex() for f in sorted((working/'out').rglob('*')) if f.is_file()}
            return {'exit':p.returncode,'stdout':p.stdout.hex(),'stderr':p.stderr.decode(errors='backslashreplace'),'files':files}
        a,b=observe(old),observe(new)
        observations.append({'case':name,'same':a==b,'original':a,'candidate':b})
        if a!=b:
            print(name, ''.join(difflib.unified_diff(a['stderr'].splitlines(True),b['stderr'].splitlines(True))),sep='\n')
    out.write_text(json.dumps(observations,indent=2))
    print(f"{sum(x['same'] for x in observations)}/{len(observations)} {python}")
    sys.exit(any(not x['same'] for x in observations))
