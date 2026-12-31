"""Factory recovery uses disposable Git repositories and a scripted GitHub boundary."""
import contextlib
import copy
import importlib.util
import io
import json
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest
from unittest.mock import patch

MODULE = Path(__file__).resolve().parents[1] / 'factory' / 'factory.py'
spec = importlib.util.spec_from_file_location('factory_under_test', MODULE)
f = importlib.util.module_from_spec(spec)
sys.modules[spec.name] = f
spec.loader.exec_module(f)


def config():
    cfg = copy.deepcopy(f.DEFAULTS)
    cfg['agents'] = {'stub': {'name': 'Test agent', 'cmd': 'unused'}}
    cfg['roles'] = dict.fromkeys(('test_writer', 'implementer', 'reviewer'), 'stub')
    cfg['pr'].update(ci_start_wait_s=0, ci_poll_s=1, ci_timeout_min=1)
    return cfg


def decode_response(response):
    code, out, _ = response
    if code:
        return None, out
    try:
        return json.loads(out), ''
    except ValueError:
        return None, out


def checks(sha='head', conclusion='SUCCESS', status='COMPLETED'):
    return {'headRefOid': sha, 'statusCheckRollup': [
        {'__typename': 'CheckRun', 'name': 'Verify', 'status': status, 'conclusion': conclusion}]}


class Clock:
    value = 0

    def monotonic(self):
        return self.value

    def sleep(self, seconds):
        self.value += seconds


class FactoryTest(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.addCleanup(self.tmp.cleanup)
        self.repo = Path(self.tmp.name)
        self.cfg = config()
        self.run_dir = self.repo / '.factory/runs/issue-1'
        self.log = f.SessionLog(self.run_dir)
        self.addCleanup(patch.stopall)
        patch('sys.stdout', new=io.StringIO()).start()

    def poll(self, responses):
        clock = Clock()
        commands = []
        iterator = iter(responses)
        last = responses[-1]

        def run(cmd, *args, **kwargs):
            nonlocal last
            commands.append(cmd)
            last = next(iterator, last)
            return last

        def query(cmd, *args):
            code, out, _ = run(cmd)
            if code:
                return None, out
            try:
                return json.loads(out), ''
            except ValueError:
                return None, out

        with patch.object(f, 'json_command', side_effect=query), \
             patch.object(f, 'run_cmd', side_effect=run), \
             patch.object(f.time, 'monotonic', clock.monotonic), \
             patch.object(f.time, 'sleep', clock.sleep):
            result = f.wait_for_ci(self.repo, self.cfg, 'factory/issue-1', 'head', self.log)
        return result, commands

    def test_network_error_and_malformed_json_retry_without_false_failure(self):
        for broken in [(1, 'connection reset', 0), (0, '{invalid', 0), (0, '{}', 0)]:
            with self.subTest(broken=broken):
                result, _ = self.poll([broken, (0, json.dumps(checks()), 0)])
                self.assertEqual(result[0], 'passed')
                self.assertEqual(self.log.count('ci_failed'), 0)

    def test_exhausted_transport_is_unavailable(self):
        result, _ = self.poll([(1, 'connection reset', 0)])
        self.assertEqual(result[0], 'unavailable')

    def test_no_checks_pending_cancelled_and_unknown_never_pass(self):
        variants = [dict(headRefOid='head', statusCheckRollup=[]),
                    checks(status='IN_PROGRESS', conclusion=None), checks(conclusion='CANCELLED'),
                    dict(headRefOid='head', statusCheckRollup=[{'unexpected': True}])]
        for data in variants:
            with self.subTest(data=data):
                result, _ = self.poll([(0, json.dumps(data), 0)])
                self.assertEqual(result[0], 'timeout')

    def test_another_head_is_never_accepted(self):
        result, _ = self.poll([(0, json.dumps(checks(sha='other')), 0)])
        self.assertEqual(result[0], 'stale')

    def test_failure_log_is_never_taken_from_an_older_commit(self):
        runs = [{'databaseId': 44, 'headSha': 'old', 'conclusion': 'failure', 'url': 'old'}]
        result, commands = self.poll([(0, json.dumps(checks(conclusion='FAILURE')), 0),
                                      (0, json.dumps(runs), 0)])
        self.assertEqual(result[0], 'failed')
        self.assertFalse(any('44' in cmd for cmd in commands))

    def test_exact_head_failure_keeps_its_log_even_if_other_runs_failed(self):
        runs = [{'databaseId': 44, 'headSha': 'old', 'conclusion': 'failure'},
                {'databaseId': 45, 'headSha': 'head', 'conclusion': 'failure', 'url': 'current'}]
        result, commands = self.poll([(0, json.dumps(checks(conclusion='FAILURE')), 0),
                                      (0, json.dumps(runs), 0), (0, 'test example ... FAILED', 0)])
        self.assertEqual(result[0], 'failed')
        self.assertIn('test example ... FAILED', result[1])
        self.assertIn(['gh', 'run', 'view', '45', '--log-failed'], commands)

    def test_legacy_status_contexts_are_checked(self):
        for state, wanted in [('SUCCESS', 'passed'), ('FAILURE', 'failed'), ('PENDING', 'timeout')]:
            with self.subTest(state=state):
                data = {'headRefOid': 'head', 'statusCheckRollup': [
                    {'__typename': 'StatusContext', 'state': state}]}
                responses = [(0, json.dumps(data), 0)]
                if wanted == 'failed':
                    responses += [(0, '[]', 0)]
                result, _ = self.poll(responses)
                self.assertEqual(result[0], wanted)

    def test_uncertain_pr_lookup_does_not_create(self):
        for response in [(1, 'offline', 0), (0, 'bad json', 0), (0, '{}', 0)]:
            with self.subTest(response=response), patch.object(f, 'run_cmd', side_effect=[(0, '', 0), response]) as run, \
                    patch.object(f, 'json_command', side_effect=lambda *a: decode_response(run(*a))):
                url, error = f.publish_pr(self.repo, 'origin', 'branch', 'master', 'Title', Path('PR.md'))
                self.assertFalse(url)
                self.assertTrue(error)
                self.assertEqual(run.call_count, 2)

    def test_lost_create_response_is_reconciled_by_lookup_on_retry(self):
        url = 'https://github.com/example/repo/pull/2'
        responses = [(0, '', 0), (0, '[]', 0), (124, 'timeout', 0),
                     (0, '', 0), (0, json.dumps([{'url': url}]), 0), (0, '', 0)]
        with patch.object(f, 'run_cmd', side_effect=responses) as run, \
             patch.object(f, 'json_command', side_effect=lambda *a: decode_response(run(*a))):
            first = f.publish_pr(self.repo, 'origin', 'branch', 'master', 'Title', Path('PR.md'))
            second = f.publish_pr(self.repo, 'origin', 'branch', 'master', 'Title', Path('PR.md'))
        self.assertTrue(first[1])
        self.assertEqual(second, (url, ''))
        self.assertEqual(sum(call.args[0][:3] == ['gh', 'pr', 'create'] for call in run.call_args_list), 1)

    def test_pr_body_update_failure_is_not_reported_as_success(self):
        with patch.object(f, 'run_cmd', side_effect=[(0, '', 0),
                (0, '[{"url":"https://github.com/o/r/pull/2"}]', 0), (1, 'offline', 0)]) as run, \
             patch.object(f, 'json_command', side_effect=lambda *a: decode_response(run(*a))):
            url, error = f.publish_pr(self.repo, 'origin', 'branch', 'master', 'Title', Path('PR.md'))
        self.assertFalse(url)
        self.assertIn('update failed', error)

    def init_git(self):
        def git(*args):
            return subprocess.check_output(['git', *args], cwd=self.repo, text=True, stderr=subprocess.DEVNULL).strip()
        git('init', '-b', 'work')
        git('config', 'user.name', 'Factory test')
        git('config', 'user.email', 'factory@example.invalid')
        (self.repo / '.git/info/exclude').write_text('.factory/\n.factory-out/\n')
        (self.repo / 'code.txt').write_text('base\n')
        git('add', '.')
        git('commit', '-qm', 'base')
        self.base = git('rev-parse', 'HEAD')
        (self.repo / 'code.txt').write_text('reviewed change\n')
        self.log.add('worktree', path=str(self.repo), branch='work', base_sha=self.base)
        self.log.add('attempt', n=1)
        self.ticket = f.Ticket('issue-1', 'Example', 'Requirement')
        return git

    def publish(self, ci=('timeout', 'pending'), failure=None):
        with patch.object(f, 'publish_pr', return_value=('', failure) if failure else
                          ('https://github.com/o/r/pull/2', '')), \
             patch.object(f, 'wait_for_ci', return_value=ci):
            return f.open_pr(self.repo, self.cfg, self.ticket, self.log, self.run_dir, self.repo,
                             'work', self.base, {'summary': 'Implemented'},
                             {'verdict': 'pass', 'findings': []}, [], self.cfg['roles'],
                             {'mode': 'existing_coverage', 'tests': []}, {})

    def test_transport_resume_reuses_exact_reviewed_commit_without_agents_or_gates(self):
        git = self.init_git()
        self.assertEqual(self.publish(failure='offline'), 2)
        sha = git('rev-parse', 'HEAD')
        self.assertEqual(f.run_state(self.log), 'publishing')
        with patch.object(f, 'publish_pr', return_value=('https://github.com/o/r/pull/2', '')), \
             patch.object(f, 'wait_for_ci', return_value=('passed', 'green')), \
             patch.object(f, 'call_agent', side_effect=AssertionError('must not run agent')), \
             patch.object(f, 'run_gates', side_effect=AssertionError('must not rerun gates')):
            self.assertEqual(f.run_ticket(self.repo, self.cfg, self.ticket, self.cfg['roles']), 0)
        self.assertEqual(git('rev-parse', 'HEAD'), sha)
        self.assertEqual(self.log.count('attempt'), 1)
        self.assertEqual(f.run_state(self.log), 'pr')

    def test_ci_timeout_cannot_be_marked_ready_and_can_resume(self):
        self.init_git()
        self.assertEqual(self.publish(), 2)
        state = f.status_snapshot(self.repo, '1')
        self.assertEqual(state['phase'], 'ci_pending')
        self.assertTrue(state['terminal'])
        self.assertEqual(self.log.count('completed'), 0)
        self.assertEqual(self.log.count('ci_failed'), 0)

    def test_changed_code_head_or_configuration_invalidates_checkpoint(self):
        for change in ('code', 'untracked', 'head', 'config'):
            with self.subTest(change=change), tempfile.TemporaryDirectory() as tmp:
                self.repo = Path(tmp)
                self.run_dir = self.repo / '.factory/runs/issue-1'
                self.log = f.SessionLog(self.run_dir)
                self.cfg = config()
                git = self.init_git()
                self.publish()
                if change == 'code':
                    (self.repo / 'code.txt').write_text('unreviewed\n')
                elif change == 'untracked':
                    (self.repo / 'new.py').write_text('unreviewed\n')
                elif change == 'head':
                    git('commit', '--allow-empty', '-qm', 'unreviewed history')
                else:
                    self.cfg['pr']['remote'] = 'elsewhere'
                with patch.object(f, 'publish_pr', side_effect=AssertionError('must not publish')):
                    self.assertEqual(f.resume_publication(self.repo, self.cfg, self.ticket, self.log, self.run_dir), 2)
                self.assertEqual(f.run_state(self.log), 'needs_human')

    def test_actual_ci_failure_keeps_implementation_feedback_and_budget(self):
        self.init_git()
        self.assertIsNone(self.publish(ci=('failed', 'test actual_bug ... FAILED')))
        self.assertEqual(self.log.count('ci_failed'), 1)
        self.assertEqual(f.run_state(self.log), 'reopened')
        self.assertEqual(self.log.last('budget')['extra'], 2)
        self.assertIn('actual_bug', self.log.last('feedback')['text'])

    def test_interrupted_publication_remains_resumable_before_pending_event(self):
        self.init_git()
        with patch.object(f, 'publish_pr', side_effect=KeyboardInterrupt):
            with self.assertRaises(KeyboardInterrupt):
                f.open_pr(self.repo, self.cfg, self.ticket, self.log, self.run_dir, self.repo,
                          'work', self.base, {}, {'verdict': 'pass'}, [], self.cfg['roles'], {}, {})
        self.assertEqual(f.run_state(self.log), 'publishing')
        self.assertTrue((self.run_dir / 'publication.json').exists())

    def test_status_wait_is_quiet_until_change_and_launches_nothing(self):
        clock = Clock()
        self.log.add('attempt', n=1)
        original = clock.sleep
        def advance(seconds):
            original(seconds)
            if clock.value == 2:
                self.log.add('completed', sha='head', url='local')
        output = io.StringIO()
        with patch.object(f.time, 'monotonic', clock.monotonic), patch.object(f.time, 'sleep', advance), \
             patch.object(f, 'call_agent', side_effect=AssertionError('no agents')), contextlib.redirect_stdout(output):
            self.assertEqual(f.cmd_status(self.repo, '1', True, True, 5, 1), 0)
        records = [json.loads(line) for line in output.getvalue().splitlines() if line.startswith('{')]
        self.assertEqual(len(records), 2)
        self.assertEqual(records[-1]['state'], 'pr')

    def test_status_timeout_and_partial_log_are_safe(self):
        self.log.add('attempt', n=1)
        with self.log.path.open('a') as stream:
            stream.write('{"event":')
        self.assertEqual(f.status_snapshot(self.repo, '1')['attempts'], 1)
        self.assertEqual(f.cmd_status(self.repo, '1', True, True, 0, 1), 124)

    def test_old_completed_run_still_reads_as_pr(self):
        self.log.add('pr', url='old', sha='old')
        self.assertEqual(f.run_state(self.log), 'pr')

    def test_complete_corrupt_log_record_is_not_silently_discarded(self):
        self.log.path.write_text('{bad json}\n')
        with self.assertRaises(json.JSONDecodeError):
            self.log.events()

    def test_missing_publication_checkpoint_stops_without_publishing(self):
        self.init_git()
        self.publish()
        (self.run_dir / 'publication.json').unlink()
        with patch.object(f, 'publish_pr', side_effect=AssertionError('must not publish')):
            self.assertEqual(f.resume_publication(self.repo, self.cfg, self.ticket, self.log, self.run_dir), 2)
        self.assertEqual(f.run_state(self.log), 'needs_human')

    def test_markdown_ticket_keeps_its_identifier_in_the_pr_title(self):
        self.init_git()
        self.ticket = f.Ticket('TICKET-076', 'Example', 'Requirement')
        with patch.object(f, 'publish_pr', return_value=('', 'offline')) as publish:
            f.open_pr(self.repo, self.cfg, self.ticket, self.log, self.run_dir, self.repo,
                      'work', self.base, {}, {'verdict': 'pass'}, [], self.cfg['roles'], {}, {})
        self.assertEqual(publish.call_args.args[4], 'TICKET-076: Example')

    def test_usage_is_optional_metadata_and_not_required_for_agent_success(self):
        for output, expected in [('no provider metadata', None),
                ('model: gpt-example\nsession id: session\ntokens used\n12,345\n', 12345)]:
            with self.subTest(output=output), patch.object(f, 'run_cmd', return_value=(0, output, 2)):
                self.assertEqual(f.call_agent(self.cfg, 'stub', 'prompt', self.repo, self.run_dir, 'implement-1', self.log), 0)
                self.assertEqual(self.log.last('agent_end').get('reported_tokens'), expected)


if __name__ == '__main__':
    unittest.main()
