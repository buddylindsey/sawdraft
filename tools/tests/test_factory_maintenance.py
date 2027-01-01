"""Real process/Git boundaries; workers and GitHub are controlled, never live AI."""
import contextlib
import io
import json
import os
from pathlib import Path
import shlex
import subprocess
import sys
import tempfile
import unittest
from unittest.mock import patch

import test_factory as original

f = original.f
ROOT = Path(__file__).resolve().parents[2]
REQUIRED = 'Linux / full verification'


def check(name=REQUIRED, conclusion='SUCCESS', status='COMPLETED', **extra):
    return dict(__typename='CheckRun', name=name, conclusion=conclusion, status=status, **extra)


class MaintenanceTest(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.repo = Path(tmp.name)
        self.cfg = original.config()
        self.cfg['pr']['required_checks'] = [REQUIRED]
        self.run_dir = self.repo / '.factory/runs/issue-1'
        self.log = f.SessionLog(self.run_dir)
        self.addCleanup(patch.stopall)
        patch('sys.stdout', new=io.StringIO()).start()
        patch('sys.stderr', new=io.StringIO()).start()

    init_git = original.FactoryTest.init_git

    def fake_gh(self, steps):
        binary = self.repo / '.factory/bin'
        binary.mkdir(parents=True, exist_ok=True)
        script = binary / 'gh'
        data = binary / 'steps.json'
        data.write_text(json.dumps(steps))
        calls = binary / 'calls.jsonl'
        script.write_text('#!' + sys.executable + '\n' + '''import json, subprocess, sys
from pathlib import Path
root = Path(__file__).parent
with (root / 'calls.jsonl').open('a') as stream:
    stream.write(json.dumps(sys.argv[1:]) + '\\n')
path = root / 'steps.json'
steps = json.loads(path.read_text())
step = steps.pop(0)
path.write_text(json.dumps(steps))
assert sys.argv[1:1+len(step['args'])] == step['args'], (sys.argv, step)
stdout = step.get('out', '')
if '@HEAD' in stdout:
    stdout = stdout.replace('@HEAD', subprocess.check_output(['git', 'rev-parse', 'HEAD'], text=True).strip())
print(stdout, end='')
print(step.get('err', 'hint: informational stderr\\n'), end='', file=sys.stderr)
sys.exit(step.get('code', 0))
''')
        script.chmod(0o755)
        patch.dict(os.environ, PATH=str(binary) + os.pathsep + os.environ['PATH']).start()
        return calls

    def test_real_json_streams_cover_issue_queue_dependency_and_issue_comments(self):
        issue = dict(number=2, title='Work', body='Depends on #1', state='OPEN', comments=[
            dict(author=None, createdAt='2026-12-30', body='Accepted detail')])
        self.fake_gh([
            dict(args=['issue', 'list'], out=json.dumps([issue]), err='hint: valid result\n'),
            dict(args=['issue', 'view', '1'], out=json.dumps(dict(state='CLOSED', stateReason='COMPLETED')), err='warning: valid result\n'),
            dict(args=['issue', 'view', '2'], out=json.dumps(issue))])
        self.cfg['queue']['type'] = 'github'
        self.assertEqual([t.id for t in f.ready_tickets(self.repo, self.cfg)], ['issue-2'])
        self.assertIn('Accepted detail', f.github_ticket(self.repo, '2').body)
        self.assertIn('warning: valid result', sys.stderr.getvalue())

    def test_json_errors_are_unavailable_with_separate_diagnostics(self):
        for code, out, expected in [(1, '{}', 'exit 1'), (0, '{bad', 'invalid JSON'), (0, '', 'empty JSON')]:
            self.fake_gh([dict(args=['pr', 'view'], out=out, code=code, err='diagnostic retained')])
            value, error = f.json_command(['gh', 'pr', 'view'], self.repo)
            self.assertIsNone(value)
            self.assertIn(expected, error)
            self.assertIn('diagnostic retained', error)
        for failure in [subprocess.TimeoutExpired(['gh'], 60, stderr=b'timed out hint'), FileNotFoundError('no gh')]:
            with patch.object(f.subprocess, 'run', side_effect=failure):
                self.assertIsNone(f.json_command(['gh'], self.repo)[0])
        for args, shape in [(['issue', 'list'], '{}'), (['issue', 'view', '1'], '[]'),
                            (['issue', 'view', '1'], '{"number":1}')]:
            self.fake_gh([dict(args=args, out=shape)])
            with self.assertRaises(SystemExit):
                if args[1] == 'list':
                    f.github_tickets(self.repo, self.cfg['queue'])
                else:
                    f.github_ticket(self.repo, '1')

    def poll(self, checks, sha='head', extra=None):
        clock = original.Clock()
        metadata = {'headRefOid': sha, 'statusCheckRollup': checks}
        answers = [(metadata, '')] + (extra or [])
        with patch.object(f, 'json_command', side_effect=lambda *a: answers.pop(0) if len(answers) > 1 else answers[0]), \
             patch.object(f.time, 'monotonic', clock.monotonic), patch.object(f.time, 'sleep', clock.sleep):
            return f.wait_for_ci(self.repo, self.cfg, 'work', 'head', self.log)

    def test_required_check_configuration_cannot_disable_verification(self):
        base = (ROOT / 'factory.toml').read_text()
        for replacement in ['required_checks = "Verify"', 'required_checks = [""]']:
            (self.repo / 'factory.toml').write_text(base.replace('required_checks = ["Linux / full verification"]', replacement))
            with self.assertRaises(SystemExit):
                f.load_config(self.repo)
        (self.repo / 'factory.toml').write_text(base.replace('wait_for_ci = true', 'wait_for_ci = false'))
        with self.assertRaises(SystemExit):
            f.load_config(self.repo)

    def test_required_checks_matrix(self):
        rows = [[], [check(name='Unrelated')], [check(name='Unrelated', conclusion='SKIPPED')]]
        rows += [[check(conclusion=c)] for c in ['SKIPPED', 'NEUTRAL', 'CANCELLED', 'TIMED_OUT', 'ACTION_REQUIRED', None]]
        rows += [[check(status='IN_PROGRESS')], [check(), check(status='QUEUED')], [None],
                 [{'name': REQUIRED, 'conclusion': 'SUCCESS'}]]
        for checks in rows:
            with self.subTest(checks=checks):
                self.assertEqual(self.poll(checks)[0], 'timeout')
        self.assertEqual(self.poll([check()], sha='old')[0], 'stale')
        self.assertEqual(self.poll([check(), check(name='Optional', conclusion='FAILURE')])[0], 'passed')
        self.cfg['pr']['required_checks'].append('Second')
        self.assertEqual(self.poll([check()])[0], 'timeout')
        self.assertEqual(self.poll([check(), check(name='Second')])[0], 'passed')

    def test_required_status_context_success_is_explicit(self):
        for state, wanted in [('SUCCESS', 'passed'), ('PENDING', 'timeout'), ('ERROR', 'failed')]:
            rows = [dict(__typename='StatusContext', context=REQUIRED, state=state)]
            self.assertEqual(self.poll(rows, extra=[([], '')] if state == 'ERROR' else None)[0], wanted)

    def test_ci_logs_are_pinned_to_required_workflow_and_exact_commit(self):
        runs = [dict(databaseId=1, headSha='old', conclusion='failure'),
                dict(databaseId=2, headSha='head', conclusion='failure'),
                dict(databaseId=3, headSha='head', conclusion='failure', url='current')]
        with patch.object(f, 'run_cmd', return_value=(0, 'test cabinet ... FAILED', 0)) as run:
            verdict, text = self.poll([check(conclusion='FAILURE', detailsUrl='https://github.com/o/r/actions/runs/3/job/4')],
                                      extra=[(runs, '')])
        self.assertEqual(verdict, 'failed')
        self.assertIn('cabinet ... FAILED', text)
        self.assertEqual([c.args[0] for c in run.call_args_list], [['gh', 'run', 'view', '3', '--log-failed']])
        verdict, text = self.poll([check(conclusion='FAILURE')], extra=[(None, 'transport unavailable')])
        self.assertEqual(verdict, 'failed')
        self.assertIn('logs unavailable', text)
        self.assertIn(REQUIRED, text)

    def test_publication_and_recovery_with_stderr_use_no_workers(self):
        git = self.init_git()
        self.cfg['queue']['type'] = 'github'
        url = 'https://github.com/o/r/pull/2'
        calls = self.fake_gh([
            dict(args=['pr', 'list'], out='[]'),
            dict(args=['pr', 'create'], out=url, code=1, err='lost response'),
            dict(args=['pr', 'list'], out=json.dumps([{'url': url}])),
            dict(args=['pr', 'edit'], out=url),
            dict(args=['pr', 'view'], out=json.dumps({'headRefOid': '@HEAD', 'statusCheckRollup': [check()]})),
            dict(args=['issue', 'edit']), dict(args=['issue', 'comment'])])
        real = f.run_cmd
        def commands(cmd, *args, **kwargs):
            return (0, '', 0) if isinstance(cmd, list) and cmd[:2] == ['git', 'push'] else real(cmd, *args, **kwargs)
        with patch.object(f, 'run_cmd', side_effect=commands), \
             patch.object(f, 'call_agent', side_effect=AssertionError('no AI')), \
             patch.object(f, 'run_gates', side_effect=AssertionError('no repeated gates')):
            result = f.open_pr(self.repo, self.cfg, self.ticket, self.log, self.run_dir, self.repo,
                               'work', self.base, {'summary': 'done'}, {'verdict': 'pass'}, [],
                               self.cfg['roles'], {'mode': 'existing_coverage'}, {})
            self.assertEqual(result, 2)
            head = git('rev-parse', 'HEAD')
            self.assertEqual(f.run_ticket(self.repo, self.cfg, self.ticket, self.cfg['roles']), 0)
        self.assertEqual(head, git('rev-parse', 'HEAD'))
        argv = [json.loads(line) for line in calls.read_text().splitlines()]
        self.assertEqual(sum(a[:2] == ['pr', 'create'] for a in argv), 1)
        self.assertEqual(argv[-2][:2], ['issue', 'edit'])
        self.assertEqual(argv[-1][:2], ['issue', 'comment'])
        self.assertEqual(f.run_state(self.log), 'pr')
        self.assertEqual(self.log.count('attempt'), 1)
        self.assertEqual(self.log.count('ci_failed'), 0)

    def test_effective_cargo_proof_cache_is_ignored_and_separate(self):
        git = self.init_git()
        (self.repo / '.gitignore').write_text('/target/\n')
        (self.repo / 'Cargo.toml').write_text('[package]\nname="factory_artifact_probe"\nversion="0.1.0"\nedition="2021"\n')
        (self.repo / 'src').mkdir()
        (self.repo / 'src/lib.rs').write_text('pub fn count() -> usize { 2 }\n')
        git('add', '-A'); git('commit', '-qm', 'probe')
        cfg = f.load_config(ROOT)
        ordinary = {**os.environ, 'CARGO_TARGET_DIR': str(self.repo / 'target/candidate')}
        proof = f.proof_env(cfg, ROOT, self.repo, ordinary)
        self.assertEqual(proof['CARGO_TARGET_DIR'], str(self.repo / 'target/failfirst'))
        for env in [ordinary, proof]:
            result = subprocess.run(['cargo', 'check', '--offline'], cwd=self.repo, env=env,
                                    text=True, capture_output=True, timeout=60)
            self.assertEqual(result.returncode, 0, result.stderr)
            metadata = json.loads(subprocess.check_output(['cargo', 'metadata', '--offline', '--format-version=1', '--no-deps'],
                                                        cwd=self.repo, env=env, text=True))
            self.assertEqual(metadata['target_directory'], env['CARGO_TARGET_DIR'])
        # Lockfile is a legitimate source file; build outputs must never be source.
        git('add', 'Cargo.lock'); git('commit', '-qm', 'lock')
        head = git('rev-parse', 'HEAD')
        blob = self.repo / 'target/failfirst/debug/representative.o'
        blob.write_bytes(b'generated')
        self.assertEqual(f.changed_files(self.repo, head), [])
        self.assertEqual(f.snapshot_tree(self.repo), git('rev-parse', 'HEAD^{tree}'))
        git('commit', '--allow-empty', '-qm', 'factory candidate')
        self.assertFalse(any('target/' in p for p in git('ls-tree', '-r', '--name-only', 'HEAD').splitlines()))
        self.assertTrue(blob.exists())

    def test_usage_counts_completed_turns_without_double_counting_representations(self):
        events = [dict(type='thread.started', thread_id='session', model='reported-model'), dict(type='turn.started'),
                  dict(type='turn.completed', id='one', usage=dict(input_tokens=100, cached_input_tokens=80, output_tokens=10)),
                  dict(type='turn.completed', id='one', usage=dict(input_tokens=100, cached_input_tokens=80, output_tokens=10)),
                  dict(type='token_count', usage=dict(input_tokens=999)), dict(type='turn.started'),
                  dict(type='turn.completed', id='two', usage=dict(input_tokens=50, cached_input_tokens=40, output_tokens=5))]
        out = '\n'.join(map(json.dumps, events)) + '\ntokens used\n999,999\n'
        with patch.object(f, 'run_cmd', return_value=(0, out, 2.25)):
            f.call_agent(self.cfg, 'stub', 'prompt', self.repo, self.run_dir, 'tests-revise-1', self.log)
        event = self.log.last('agent_end')
        self.assertEqual(event['role'], 'test_writer')
        self.assertEqual(event['model'], 'reported-model')
        self.assertEqual(event['secs'], 2.25)
        self.assertEqual(event['usage'], dict(input_tokens=150, cached_input_tokens=120,
                         uncached_input_tokens=30, output_tokens=15, total_tokens=165))
        self.assertEqual(event['reported_tokens'], 165)
        self.log.add('agent_end', agent='other', step='implement-1', secs=1)
        snapshot = f.status_snapshot(self.repo, '1')
        self.assertEqual(snapshot['usage']['total_tokens'], 165)
        self.assertEqual(snapshot['usage_coverage']['total_tokens'], 1)
        self.assertEqual(snapshot['agent_runs'], 2)

    def test_unknown_partial_and_invalid_usage_is_not_fabricated(self):
        for records, expected in [([], None), ([dict(input_tokens=20, output_tokens=3)], 23),
                ([dict(input_tokens=20, output_tokens=3), dict(output_tokens=2)], None),
                ([dict(input_tokens=True, output_tokens=-1)], None)]:
            out = '\n'.join(json.dumps(dict(type='turn.completed', usage=r)) for r in records)
            metadata = f.agent_metadata(out, {'cmd': 'codex exec --model configured-model'})
            self.assertEqual(metadata.get('reported_tokens'), expected)
            self.assertIsNone(metadata.get('usage', {}).get('cached_input_tokens'))
        self.assertNotIn('model', f.agent_metadata('', {'cmd': 'python3 -m provider'}))
        self.assertEqual(f.status_snapshot(self.repo, '1')['usage']['input_tokens'], None)
        self.assertIsNone(f.status_snapshot(self.repo, '1')['reported_tokens'])
        invalid = f.agent_metadata(json.dumps(dict(type='turn.completed', usage=dict(input_tokens=10, cached_input_tokens=30, output_tokens=2))), {})
        self.assertIsNone(invalid['usage']['uncached_input_tokens'])

    def test_every_supported_prompt_delivery_and_optional_provider_remains_usable(self):
        for mode in ['arg', 'stdin', 'file']:
            script = self.repo / 'worker.py'
            script.write_text('import sys\nfrom pathlib import Path\n'
                              'mode=sys.argv[1]\n'
                              'text=sys.stdin.read() if mode=="stdin" else (Path(sys.argv[2]).read_text() if mode=="file" else sys.argv[2])\n'
                              'assert text=="bounded task"\nprint("provider without usage")\n')
            cmd = shlex.join([sys.executable, str(script), mode]) + (' {prompt_file}' if mode == 'file' else '')
            self.cfg['agents']['stub'] = {'cmd': cmd, 'prompt': mode}
            self.assertEqual(f.call_agent(self.cfg, 'stub', 'bounded task', self.repo, self.run_dir, f'implement-{mode}', self.log), 0)
            self.assertNotIn('reported_tokens', self.log.last('agent_end'))

    def test_effective_prompts_preserve_correctness_and_verification_allocation(self):
        cfg = f.load_config(ROOT)
        for role, extra in [('tests', 'tests_extra'), ('tests_revise', 'tests_extra'), ('implement', 'extra'), ('review', 'review_extra')]:
            rendered = f.render(f.load_prompt(ROOT, cfg, role), extra=cfg['prompt'][extra], out_dir=f.OUT)
            for phrase in ['targeted searches', 'temporary logs outside the worktree', 'coordinator owns comprehensive verification']:
                self.assertIn(phrase, rendered)
            self.assertIn('Session', rendered)
            if role.startswith('tests'):
                self.assertIn('independent', rendered)
            if role == 'review':
                self.assertIn('standards', rendered)
                self.assertIn('specification', rendered)
                self.assertIn('Do not invoke another review skill', rendered)
        self.assertEqual(cfg['roles'], dict(test_writer='codex', implementer='codex', reviewer='codex-review'))
        self.assertIn('--json', cfg['agents']['codex']['cmd'])
        self.assertIn('claude', cfg['agents'])

    def test_failure_diagnostics_survive_command_temporary_cleanup(self):
        for name, diagnostic in [('dependencies', 'error: failed to select a version for walnut'),
                ('compilation', 'error[E0425]: cannot find value width'), ('clippy', 'error: unused variable'),
                ('format', 'Diff in src/lib.rs:1'), ('tests', 'test drawer_width ... FAILED')]:
            cmd = shlex.join([sys.executable, '-c', 'import sys,tempfile\nwith tempfile.TemporaryDirectory() as p:\n print(' + repr(diagnostic) + ',file=sys.stderr)\nsys.exit(1)'])
            ok, _, feedback = f.run_gates([dict(name=name, cmd=cmd)], self.repo, self.cfg, dict(os.environ), self.log, self.run_dir, 'diagnostic')
            self.assertFalse(ok)
            self.assertIn(diagnostic, feedback)
            self.assertIn('Full log:', feedback)
            self.assertIn(diagnostic, (self.run_dir / f'diagnostic-{name}.log').read_text())
        self.assertLessEqual(len(f.tail('x' * 50000)), 12000)

    def scripted_run(self, challenge=False, verification=False, tamper=False):
        git = self.init_git()
        (self.repo / '.gitignore').write_text('/target/\n')
        (self.repo / 'code.txt').write_text('1\n')
        git('add', '-A'); git('commit', '-qm', 'fixture')
        self.base = git('rev-parse', 'HEAD')
        if verification:
            self.ticket.body += '\n**Work type:** verification\n'
        self.log.path.unlink()
        self.cfg['tests']['paths'] = ['tests/**']
        self.cfg['tests']['reproof_env'] = {'CARGO_TARGET_DIR': '{worktree}/target/failfirst'}
        self.cfg['run']['base'] = 'work'
        self.cfg['pr']['mode'] = 'local'
        self.cfg['env']['CARGO_TARGET_DIR'] = str(self.repo / 'target/candidate')
        count_file = self.run_dir / 'commands.log'
        count_code = f"from pathlib import Path; p=Path({str(count_file)!r}); p.open('a').write('{{name}}\\n')"
        def cmd(name):
            return shlex.join([sys.executable, '-c', count_code.replace('{name}', name)])
        self.cfg['gate'] = [dict(name=n, cmd=cmd(n)) for n in ['format', 'lint', 'full-tests']]
        self.cfg['final'] = dict(name='remaining', cmd=cmd('headless-release-python'))
        self.cfg['tests']['check'] = [cmd('lock-format')]
        steps = []
        def write_plan(wt, target, revision=False):
            path = wt / 'tests/check.py'
            path.parent.mkdir(exist_ok=True)
            path.write_text('import os\nfrom pathlib import Path\n'
                            'p=Path(os.environ["CARGO_TARGET_DIR"]); p.mkdir(parents=True,exist_ok=True)\n'
                            '(p/"generated.o").write_text("object")\n'
                            'print("TARGET="+str(p))\n'
                            f'assert Path("code.txt").read_text().strip()=="{target}", "expected {target}"\n')
            plan = dict(mode='failing_tests', approach='Read expected value through public fixture', tests=[
                dict(name='value', file='tests/check.py', cmd=shlex.join([sys.executable, 'tests/check.py']),
                     expected_failure=f'expected {target}')])
            if verification:
                plan.update(mode='verification', justification='Verify the existing fixture value; no production change needed.')
            if revision:
                plan.update(decision='revised', revision_note='Correct independently specified value')
            (wt / f.OUT / 'test_plan.json').write_text(json.dumps(plan))
        def agent(cfg, name, prompt, wt, run_dir, step, log):
            steps.append(step)
            if step.startswith('tests-revise'):
                write_plan(wt, '3', True)
            elif step.startswith('tests-'):
                write_plan(wt, '1' if verification else '2')
            elif step.startswith('implement'):
                if tamper and step == 'implement-1':
                    (wt / 'tests/check.py').write_text('raise SystemExit(0)\n')
                target = '3' if challenge else '2'
                if not verification:
                    (wt / 'code.txt').write_text(target+'\n')
                state = 'test_challenge' if challenge and step == 'implement-1' else 'done'
                (wt / f.OUT / 'result.json').write_text(json.dumps(dict(status=state, summary='Value corrected', criteria=[])))
            elif step.startswith('review'):
                gate_text = (wt / f.OUT / 'gates.md').read_text()
                self.assertIn('full-tests', gate_text)
                self.assertIn('Checks the coordinator will run after a passing review', gate_text)
                self.assertIn(self.cfg['final']['cmd'], gate_text)
                self.assertNotIn('headless-release-python', count_file.read_text().splitlines())
                (wt / f.OUT / 'review.json').write_text(json.dumps(dict(verdict='pass', findings=[])))
            return 0
        def setup(*args):
            self.log.add('worktree', path=str(self.repo), branch='work', base_sha=self.base)
            return self.repo, 'work', self.base
        with patch.object(f, 'call_agent', side_effect=agent), patch.object(f, 'setup_worktree', side_effect=setup):
            self.assertEqual(f.run_ticket(self.repo, self.cfg, self.ticket, self.cfg['roles']), 0)
        records = count_file.read_text().splitlines()
        for command in ['format', 'lint', 'full-tests', 'headless-release-python']:
            self.assertEqual(records.count(command), 1, records)
        self.assertEqual(records.count('lock-format'), 2 if challenge else 1)
        self.assertEqual(steps.count('review-2' if challenge or tamper else 'review-1'), 1)
        self.assertEqual(self.log.count('attempt'), 2 if challenge or tamper else 1)
        written = self.log.last('tests_written')
        self.assertEqual(f.locked_violations(self.repo, written['locked']), [])
        expected = '1' if verification else ('3' if challenge else '2')
        self.assertIn('expected '+expected, (self.repo / 'tests/check.py').read_text())
        if verification:
            self.assertIn('Verification of existing behavior', (self.run_dir / 'PR.md').read_text())
            self.assertNotIn('failed (exit', (self.run_dir / 'PR.md').read_text())
            self.assertEqual((self.repo / 'code.txt').read_text(), '1\n')
            self.assertEqual(self.log.count('fail_first'), 0)
        proof_logs = [] if verification else [self.run_dir / 'failfirst-1-1.log']
        if challenge:
            proof_logs.append(self.run_dir / 'refailfirst-1-1.log')
            self.assertEqual(self.log.count('test_revision'), 1)
        for path in proof_logs:
            self.assertIn('TARGET='+str(self.repo / 'target/failfirst'), path.read_text())
        candidate_log = self.run_dir / ('gates-2-locked-test-value.log' if challenge or tamper else 'gates-1-locked-test-value.log')
        self.assertIn('TARGET='+str(self.repo / 'target/candidate'), candidate_log.read_text())
        self.assertFalse(any(p.startswith('target/') for p in git('ls-tree', '-r', '--name-only', 'HEAD').splitlines()))
        self.assertEqual(f.run_state(self.log), 'pr')

    def test_normal_factory_execution_runs_each_gate_once_without_live_workers(self):
        self.scripted_run()

    def test_challenge_revision_reproves_and_relocks_with_isolated_artifacts(self):
        self.scripted_run(challenge=True)

    def test_verification_only_deliverable_reaches_pr_without_production_edits(self):
        self.scripted_run(verification=True)

    def test_verification_tests_are_still_locked_and_tampering_is_restored(self):
        self.scripted_run(verification=True, tamper=True)
        self.assertTrue(any('You changed locked tests' in e.get('text', '') for e in self.log.events()))

    def test_verification_cannot_bypass_opt_in_or_accept_a_failing_check(self):
        git = self.init_git()
        git('checkout', '--', 'code.txt')
        self.cfg['tests']['max_attempts'] = 1
        for marked, command, justification, expected in [
                (False, 'true', 'Existing behavior', 'explicit'),
                (True, 'false', 'Existing behavior', 'failed'),
                (True, '', 'Existing behavior', 'focused check'),
                (True, 'true', '', 'justification')]:
            self.ticket.body = 'Work type: verification' if marked else 'Fix a bug'
            self.log.path.unlink(missing_ok=True)
            def agent(cfg, name, prompt, wt, run_dir, step, log):
                (wt / f.OUT / 'test_plan.json').write_text(json.dumps(dict(
                    mode='verification', tests=[dict(name='check', cmd=command)],
                    justification=justification)))
            with patch.object(f, 'call_agent', side_effect=agent), \
                 patch.object(f, 'needs_human', return_value=2), self.assertRaises(f.Stop):
                f.write_tests(self.repo, self.cfg, self.ticket, self.cfg['roles'], self.repo,
                              self.base, self.run_dir, self.log, dict(os.environ))
            self.assertIn(expected, self.log.last('feedback')['text'])
            self.assertIsNone(self.log.last('tests_written'))

    def test_verification_uses_existing_commands_without_inventing_new_tests(self):
        git = self.init_git()
        git('checkout', '--', 'code.txt')
        self.ticket.body = 'Work type: verification'
        def agent(cfg, name, prompt, wt, run_dir, step, log):
            (wt / f.OUT / 'test_plan.json').write_text(json.dumps(dict(
                mode='verification', tests=[dict(name='existing', cmd='test -f code.txt')],
                justification='The existing fixture is present.')))
        with patch.object(f, 'call_agent', side_effect=agent):
            plan, locked = f.write_tests(self.repo, self.cfg, self.ticket, self.cfg['roles'],
                                        self.repo, self.base, self.run_dir, self.log, dict(os.environ))
        self.assertEqual(locked, {})
        self.assertEqual(plan['verification'][0]['exit'], 0)

    def test_verification_opt_in_uses_only_unfenced_original_issue_description(self):
        marker = 'Work type: verification'
        cases = [
            (marker, '', True), (marker, 'Some discussion', True), ('**Work type:** verification', '', True),
            ('Fix a bug', '', False), ('Fix a bug', marker, False),
            ('', marker, False), (None, marker, False),
            ('```markdown\n' + marker + '\n```', '', False),
            ('~~~markdown\n' + marker + '\n~~~', '', False),
            ('````markdown\n```\n' + marker + '\n````', '', False),
            ('```markdown\n' + marker, '', False),
            ('    ' + marker, '', False),
            ('```\nexample\n```\n' + marker, '', True),
            ('~~~\nexample\n~~~\n' + marker, '', True)]
        for description, comment, expected in cases:
            with self.subTest(description=description, comment=comment):
                issue = dict(number=1, title='Task', body=description, state='OPEN', comments=[
                    dict(author=None, createdAt='2026-12-31', body=comment)])
                with patch.object(f, 'gh_json', return_value=issue):
                    ticket = f.github_ticket(self.repo, '1')
                self.assertEqual(f.verification_ticket(ticket), expected)
                self.assertIn(comment, ticket.body, 'Discussion must still reach workers')
                self.assertEqual(f.verification_ticket(f.Ticket('T-1', 'Task', description or '')), expected)

    def test_saved_verification_plan_cannot_reuse_a_comment_only_opt_in(self):
        self.init_git()
        self.ticket.body = 'Work type: verification'
        self.ticket.description = 'Fix a bug'
        self.log.add('tests_written', plan=dict(mode='verification'), locked={})
        with patch.object(f, 'needs_human', return_value=2), \
             patch.object(f, 'call_agent', side_effect=AssertionError('no worker')), self.assertRaises(f.Stop):
            f.write_tests(self.repo, self.cfg, self.ticket, self.cfg['roles'], self.repo,
                          self.base, self.run_dir, self.log, dict(os.environ))

    def cargo_fixture(self):
        binary = self.repo / '.factory/bin'
        binary.mkdir(parents=True, exist_ok=True)
        cargo = binary / 'cargo'
        cargo.write_text('#!' + sys.executable + '\nimport sys\n'
                         'print("running 0 tests")\n'
                         'print("test result: ok. 0 passed; 0 failed; 13 filtered out")\n')
        cargo.chmod(0o755)
        return shlex.join([str(cargo), 'test', 'misspelled_filter'])

    def test_zero_test_verification_is_rejected_before_locking(self):
        git = self.init_git()
        git('checkout', '--', 'code.txt')
        self.ticket.body = 'Work type: verification'
        self.cfg['tests']['max_attempts'] = 1
        command = self.cargo_fixture()
        def agent(cfg, name, prompt, wt, run_dir, step, log):
            (wt / f.OUT / 'test_plan.json').write_text(json.dumps(dict(mode='verification',
                tests=[dict(name='filtered test', cmd=command)], justification='Exercise the case.')))
        with patch.object(f, 'call_agent', side_effect=agent), \
             patch.object(f, 'needs_human', return_value=2), self.assertRaises(f.Stop):
            f.write_tests(self.repo, self.cfg, self.ticket, self.cfg['roles'], self.repo,
                          self.base, self.run_dir, self.log, dict(os.environ))
        self.assertIsNone(self.log.last('tests_written'))
        self.assertIn('no passing tests executed', self.log.last('feedback')['text'])

    def test_zero_test_verification_is_rejected_again_after_implementation(self):
        self.init_git()
        self.log.path.unlink(missing_ok=True)
        self.ticket.body = 'Work type: verification'
        self.cfg['run']['max_attempts'] = 1
        plan = dict(mode='verification', tests=[dict(name='filtered test', cmd=self.cargo_fixture())])
        def agent(cfg, name, prompt, wt, run_dir, step, log):
            self.assertEqual(step, 'implement-1', 'Zero-test results must never reach review')
            (wt / f.OUT / 'result.json').write_text(json.dumps(dict(status='done', criteria=[])))
        with patch.object(f, 'setup_worktree', return_value=(self.repo, 'work', self.base)), \
             patch.object(f, 'write_tests', return_value=(plan, {})), \
             patch.object(f, 'call_agent', side_effect=agent), \
             patch.object(f, 'needs_human', return_value=2):
            self.assertEqual(f.run_ticket(self.repo, self.cfg, self.ticket, self.cfg['roles']), 2)
        self.assertIn('no passing tests executed', self.log.last('feedback')['text'])
        self.assertIsNone(self.log.last('completed'))

    def test_verification_accepts_executed_tests_and_non_runner_commands(self):
        cases = [
            ('cargo test filter', 'test result: ok. 1 passed; 0 failed; 13 filtered out', True),
            ('cargo test filter', 'test result: ok. 0 passed; 0 failed\n'
             'test result: ok. 2 passed; 0 failed\ntest result: ok. 0 passed; 0 failed', True),
            ('cargo +stable test missing', 'test result: ok. 0 passed; 0 failed; 1 ignored', False),
            ('cargo test --no-run', 'Finished test profile', False),
            ('cargo --quiet test --no-run', '', False),
            ('cargo +stable --color never test --no-run', '', False),
            ('cargo test filter', 'test result: FAILED. 1 passed; 1 failed', False),
            ('cargo test filter', '\x1b[32mtest result: ok. 1 passed; 0 failed\x1b[0m', True),
            ('python3 native_walkthrough.py', 'Walkthrough passed', True),
            ('python3 wrapper.py', 'test result: ok. 0 passed; 0 failed', False)]
        for command, output, expected in cases:
            with self.subTest(command=command, output=output), patch.object(f, 'run_cmd', return_value=(0, output, 0)):
                ok, _, _ = f.run_gates([dict(name='verify', cmd=command, verification=True)],
                    self.repo, self.cfg, dict(os.environ), self.log, self.run_dir, 'probe')
                self.assertEqual(ok, expected)
        with patch.object(f, 'run_cmd', return_value=(0, 'test result: ok. 0 passed; 0 failed', 0)):
            ok, _, _ = f.run_gates([dict(name='ordinary gate', cmd='cargo test')],
                self.repo, self.cfg, dict(os.environ), self.log, self.run_dir, 'ordinary')
        self.assertTrue(ok, 'This guard is scoped to verification evidence')

    def test_failed_preflight_consumes_no_worker_attempt_and_can_be_retried(self):
        self.init_git()
        self.log.path.unlink(missing_ok=True)
        self.cfg['run']['preflight'] = "printf 'missing native dependency'; exit 1"
        with patch.object(f, 'setup_worktree', return_value=(self.repo, 'work', self.base)), \
             patch.object(f, 'call_agent', side_effect=AssertionError('must not start workers')):
            self.assertEqual(f.run_ticket(self.repo, self.cfg, self.ticket, self.cfg['roles']), 2)
            self.assertEqual(self.log.count('attempt'), 0)
            self.assertEqual(self.log.count('test_attempt'), 0)
            self.assertIsNone(self.log.last('needs_human'))
            self.assertEqual(f.status_snapshot(self.repo, '1')['state'], 'preflight_failed')
            self.assertEqual(f.cmd_status(self.repo, '1', wait=True, timeout=0), 2)
            self.assertIn('missing native dependency', (self.run_dir / 'preflight.log').read_text())
            self.cfg['run']['preflight'] = 'true'
            with patch.object(f, 'write_tests', side_effect=f.Stop(7)) as write_tests:
                self.assertEqual(f.run_ticket(self.repo, self.cfg, self.ticket, self.cfg['roles']), 7)
                write_tests.assert_called_once()
                self.assertFalse(f.status_snapshot(self.repo, '1')['terminal'])

    def test_workers_inherit_build_environment_with_profile_overrides(self):
        self.cfg['env'] = {'CARGO_TARGET_DIR': '{repo}/target/shared', 'CARGO_BUILD_JOBS': '3'}
        self.cfg['agents']['stub'] = dict(
            cmd=shlex.join([sys.executable, '-c',
                 'import os,json; print(json.dumps({k:os.environ[k] for k in ["CARGO_TARGET_DIR","CARGO_BUILD_JOBS"]}))']),
            env={'CARGO_BUILD_JOBS': '2'})
        self.assertEqual(f.call_agent(self.cfg, 'stub', 'task', self.repo, self.run_dir, 'implement-1', self.log), 0)
        actual = json.loads((self.run_dir / 'implement-1.agent.log').read_text())
        self.assertEqual(actual, dict(CARGO_TARGET_DIR=str(self.repo / 'target/shared'), CARGO_BUILD_JOBS='2'))

    def test_intermittent_base_probe_uses_proof_cache_without_losing_investigation(self):
        git = self.init_git()
        self.cfg['tests'].update(rerun='unused', rerun_count=3,
                                reproof_env={'CARGO_TARGET_DIR': '{worktree}/target/failfirst'})
        self.log.add('test_failures', names=['test_unstable'])
        env = {**os.environ, 'CARGO_TARGET_DIR': str(self.repo / 'target/candidate')}
        with patch.object(f, 'rerun', side_effect=[(1, 3), (1, 3)]) as rerun:
            verdict, _, _ = f.check_intermittent(self.repo, self.cfg, self.repo, self.base, env,
                                                self.log, self.run_dir, {'tests': []}, 1)
        self.assertEqual(verdict, 'base')
        self.assertEqual(rerun.call_count, 2)
        self.assertEqual(rerun.call_args_list[0].args[2]['CARGO_TARGET_DIR'], str(self.repo / 'target/candidate'))
        self.assertEqual(rerun.call_args_list[1].args[2]['CARGO_TARGET_DIR'], str(self.repo / 'target/failfirst'))
        self.assertEqual(self.log.last('flake_check')['base_runs'], 3)

    def test_successful_new_pr_with_stderr_completes_bookkeeping(self):
        self.init_git()
        self.cfg['queue']['type'] = 'github'
        url = 'https://github.com/o/r/pull/2'
        calls = self.fake_gh([
            dict(args=['pr', 'list'], out='[]'), dict(args=['pr', 'create'], out=url),
            dict(args=['pr', 'view'], out=json.dumps({'headRefOid': '@HEAD', 'statusCheckRollup': [check()]})),
            dict(args=['issue', 'edit']), dict(args=['issue', 'comment'])])
        real = f.run_cmd
        def commands(cmd, *args, **kwargs):
            return (0, '', 0) if isinstance(cmd, list) and cmd[:2] == ['git', 'push'] else real(cmd, *args, **kwargs)
        with patch.object(f, 'run_cmd', side_effect=commands):
            self.assertEqual(f.open_pr(self.repo, self.cfg, self.ticket, self.log, self.run_dir, self.repo,
                             'work', self.base, {}, {'verdict': 'pass'}, [], self.cfg['roles'], {}, {}), 0)
        self.assertEqual(self.log.last('ci')['verdict'], 'passed')
        self.assertEqual(self.log.count('completed'), 1)
        self.assertEqual(len(calls.read_text().splitlines()), 5)


if __name__ == '__main__':
    unittest.main()
