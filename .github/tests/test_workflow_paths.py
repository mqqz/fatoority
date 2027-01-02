"""Routing regressions for workflow-level path filters (no GitHub credentials)."""
from pathlib import Path
import re
import runpy
import shlex
import subprocess
import unittest

import yaml

ROOT = Path(__file__).resolve().parents[2]
PACKAGES = ('dart', 'kotlin', 'dotnet', 'python', 'javascript')
WORKFLOWS = {
    path.stem: yaml.load(path.read_text(), Loader=yaml.BaseLoader)
    for path in (ROOT / '.github/workflows').glob('*.yml')
}


def matches(path, pattern):
    """Match the *, **, **/ and !(*.md) subset used by these workflow paths."""
    tokens = re.split(r'(!\(\*\.md\)|\*\*/|\*\*|\*)', pattern)
    expressions = {'!(*.md)': r'(?![^/]*\.md$)[^/]*', '**/': '(?:.*/)?', '**': '.*', '*': '[^/]*'}
    return re.fullmatch(''.join(expressions.get(t, re.escape(t)) for t in tokens), path) is not None


def event_paths(workflow, event):
    """Paths that start the workflow's jobs for ``event``.

    A workflow whose required checks must report on every pull request has no
    workflow-level ``pull_request.paths``; its ``changes`` or ``plan`` job filters.
    """
    trigger = workflow['on'].get(event) or {}
    if 'paths' in trigger:
        return trigger['paths']
    if event == 'pull_request':
        for job, key in (('changes', 'rust'), ('plan', 'run')):
            filters = job_filters(workflow, job)
            if filters:
                return filters[key]
    return []


def selected(path, event='pull_request'):
    return {
        name for name, workflow in WORKFLOWS.items()
        if event in workflow['on'] and included(path, event_paths(workflow, event))
    }


def included(path, patterns):
    """The last matching pattern decides; a leading ! excludes."""
    result = False
    for pattern in patterns:
        if matches(path, pattern.removeprefix('!')):
            result = not pattern.startswith('!')
    return result


def job_filters(workflow, job):
    """Read the named filters from the job's paths-filter step, if present."""
    for step in workflow.get('jobs', {}).get(job, {}).get('steps', []):
        if step.get('uses', '').startswith('dorny/paths-filter@'):
            return yaml.load(step['with']['filters'], Loader=yaml.BaseLoader)
    return {}


class WorkflowPaths(unittest.TestCase):
    def test_matcher_handles_root_and_nested_paths(self):
        self.assertTrue(matches('Cargo.toml', '**/Cargo.toml'))
        self.assertTrue(matches('scripts/probe/Cargo.toml', '**/Cargo.toml'))
        self.assertTrue(matches('bindings/js/examples/demo.mjs', 'bindings/*/examples/**'))
        self.assertFalse(matches('bindings/js/nested/examples/demo.mjs', 'bindings/*/examples/**'))
        self.assertFalse(matches('docs/README.md', 'README.md'))

    def test_docs_do_not_start_package_builds(self):
        for path in ['docs/index.md', 'docs/sdk/reference/qr.md', 'docs/assets/examples/c/signing.c', 'mkdocs.yml']:
            with self.subTest(path=path):
                self.assertEqual(selected(path), {'docs'})
                self.assertEqual(selected(path, 'push'), {'docs'})
        for path in ['CONTRIBUTING.md', 'bindings/js/README.md', 'bindings/python/README.md']:
            with self.subTest(path=path):
                self.assertEqual(selected(path), set())
        # Packaged notices are content, not documentation.
        self.assertIn('dart', selected('THIRD_PARTY_NOTICES.md'))
        self.assertIn('dart', selected('fatoora-core/tests/fixtures/business-rules/NOTICE.md'))

    def test_language_only_edits(self):
        cases = {
            'bindings/python/fatoora/api.py': {'python', 'docs'},
            'bindings/js/index.mjs': {'javascript'},
            'bindings/dotnet/tests/Program.cs': {'dotnet'},
            'bindings/kotlin/src/main/kotlin/Runtime.kt': {'kotlin'},
            'bindings/dart/lib/fatoority.dart': {'dart'},
            'scripts/build_dart.py': {'dart', 'rust'},
            'scripts/package_dart.py': {'dart', 'rust'},
            'scripts/package_dotnet.py': {'dotnet', 'rust'},
            'scripts/build_kotlin.py': {'kotlin', 'rust'},
            'scripts/check_dotnet_linux.py': {'dart', 'dotnet', 'kotlin', 'release', 'rust'},
            'scripts/check_wasm_size.py': {'javascript', 'rust'},
            'fuzz/seeds/xml_parse/malformed.xml': {'fuzz'},
        }
        for path, expected in cases.items():
            with self.subTest(path=path):
                self.assertEqual(selected(path), expected)

    def test_dotnet_sdk_selection_triggers_only_dotnet(self):
        for event in ('pull_request', 'push'):
            with self.subTest(event=event):
                self.assertEqual(selected('global.json', event), {'dotnet'})

    def test_core_and_bridge_changes_reach_consumers(self):
        consumers = {'rust', 'python', 'javascript', 'dotnet', 'kotlin', 'dart'}
        for path in ['fatoora-core/src/invoice.rs', 'fatoora-core/assets/schema.xsd']:
            self.assertEqual(selected(path), consumers | {'fuzz'})
        self.assertEqual(selected('fatoora-ffi/src/crypto.rs'), consumers)
        self.assertEqual(selected('fatoora-core/tests/fixtures/sdk-parity/manifest.json'), consumers)
        for path in ['fatoora-cli/src/main.rs', 'fatoora-core/tests/csr.rs', 'fatoora-core/examples/qr.rs',
                     'fatoora-ffi/tests/ffi_smoke.rs']:
            with self.subTest(path=path):
                self.assertTrue(selected(path) <= {'rust', 'docs'})
                self.assertIn('rust', selected(path))

    def test_release_metadata_reaches_rust_and_its_own_package_only(self):
        # rust.yml runs scripts/check_release.py for every package, so a version
        # in one manifest does not have to start the other packages.
        for path, package in {
            'fuzz/Cargo.lock': 'fuzz',
            'scripts/xsd-compat/Cargo.lock': None,
            'bindings/python/pyproject.toml': 'python', 'bindings/python/uv.lock': 'python',
            'bindings/js/package.json': 'javascript', 'bindings/js/package-lock.json': 'javascript',
            'bindings/dotnet/Fatoora.csproj': 'dotnet',
            'bindings/kotlin/build.gradle.kts': 'kotlin',
            'bindings/dart/pubspec.yaml': 'dart',
        }.items():
            with self.subTest(path=path):
                self.assertEqual(selected(path), {'rust', package} - {None})
        # release/* branches always change this one, and run the release and local example jobs.
        self.assertEqual(selected('fatoora-cli/Cargo.toml'), {'rust', 'release', 'docs'})
        steps = [step.get('run', '') for step in WORKFLOWS['rust']['jobs']['coverage']['steps']
                 if 'if' not in step]
        self.assertIn('python3 scripts/check_release.py', steps)
        for path in ['Cargo.toml', 'Cargo.lock']:
            self.assertTrue({'rust', 'release', 'dart', 'kotlin', 'dotnet', 'python', 'javascript'} <= selected(path))

    def test_versions_in_texts_start_only_the_light_check(self):
        namespace = runpy.run_path(str(ROOT / 'scripts/check_release.py'))
        for path in [*namespace['CHANGELOGS'], *namespace['INSTALL_GUIDES']]:
            for event in ('pull_request', 'push'):
                with self.subTest(path=path, event=event):
                    self.assertEqual(selected(path, event), {'workflow-checks'})

    def test_generated_bindings_reach_the_combined_check(self):
        for path in [
            'bindings/c/fatoora.h', 'bindings/c/generated/Config.h',
            'bindings/cpp/fatoora/Config.hpp', 'bindings/python/native/generated/Config.cpp',
            'bindings/js/generated/Config.mjs', 'bindings/dotnet/generated/Config.cs',
            'bindings/kotlin/generated/facade/com/fatoora/Config.kt',
            'scripts/generate_bindings.py', 'scripts/generate_c_facade.py',
            'scripts/generate_dotnet.py', 'scripts/generate_kotlin.py',
            'scripts/install_dotnet_generator.py', 'scripts/install_kotlin_generator.py',
            'scripts/patches/diplomat-kotlin.patch', 'scripts/c_facade_runtime.c',
            'scripts/js-wasm.mjs',
        ]:
            with self.subTest(path=path):
                self.assertIn('rust', selected(path))

    def test_docs_follow_included_examples_and_c_headers(self):
        for page in (ROOT / 'docs').rglob('*.md'):
            for snippet in re.findall(r'--8<--\s*"([^":]+)', page.read_text()):
                with self.subTest(snippet=snippet):
                    self.assertIn('docs', selected(snippet))
        self.assertIn('docs', selected('bindings/c/generated/Xml.h'))
        self.assertIn('docs', selected('scripts/check_c_reference.py'))
        self.assertNotIn('scripts/check_c_reference.py', str(WORKFLOWS['rust']['jobs']))

    def test_docs_follow_the_api_reference_sources(self):
        for path in [
            'bindings/python/fatoora/__init__.py', 'bindings/python/fatoora/_async.py',
            'bindings/js/index.d.mts', 'bindings/js/raw.d.mts', 'bindings/js/errors.d.mts',
            'bindings/dotnet/generated/Config.cs', 'bindings/dotnet/src/ZatcaClient.cs',
            'bindings/kotlin/generated/facade/com/fatoora/Config.kt',
            'bindings/kotlin/src/main/kotlin/com/fatoora/Errors.kt',
            'bindings/kotlin/src/main/kotlin/com/fatoora/Coroutines.kt',
        ]:
            for event in ('pull_request', 'push'):
                with self.subTest(path=path, event=event):
                    self.assertTrue((ROOT / path).is_file())
                    self.assertIn('docs', selected(path, event))

    def test_referenced_scripts_trigger_their_workflow(self):
        for name, workflow in WORKFLOWS.items():
            for script in re.findall(r'\bscripts/[\w/-]+\.py', str(workflow['jobs'])):
                with self.subTest(workflow=name, script=script):
                    self.assertIn(name, selected(script))

    def test_each_workflow_and_both_event_filters_stay_covered(self):
        for name, workflow in WORKFLOWS.items():
            events = workflow['on']
            self.assertIn('workflow_dispatch', events, name)
            for event in ('pull_request', 'push'):
                if event not in events or (event == 'push' and name == 'release'):
                    continue
                paths = event_paths(workflow, event)
                self.assertTrue(paths, (name, event))
                self.assertIn(name, selected(f'.github/workflows/{name}.yml', event))
                # Keep matching semantics limited to this test's supported subset.
                self.assertFalse(any(re.search(r'[!?+\[\]]', p.removeprefix('!').replace('!(*.md)', '')) for p in paths))
            if 'push' in events and 'pull_request' in events and name != 'release':
                push = event_paths(workflow, 'push')
                # Package pushes exclude Markdown last. PR filters express it inline.
                if push[-1] == '!bindings/**/*.md':
                    push = [re.sub(r'^(bindings/.*)/\*\*$', r'\1/**/!(*.md)', p) for p in push[:-1]]
                self.assertEqual(push, event_paths(workflow, 'pull_request'), name)

    def test_required_rust_checks_report_on_every_pull_request(self):
        # Branch rules require these checks; a workflow-level path filter would
        # leave them pending forever on PRs that skip the workflow.
        rust = WORKFLOWS['rust']
        self.assertNotIn('paths', rust['on']['pull_request'])
        # Fail open: a failed filter leaves its output empty, which must not read as 'false'.
        self.assertIn("steps.filter.outputs.rust != 'false'", rust['jobs']['changes']['outputs']['rust'])
        for job in ('coverage', 'fresh-consumer', 'semver-checks'):
            with self.subTest(job=job):
                self.assertEqual(rust['jobs'][job]['needs'], 'changes')
                self.assertIn('!cancelled()', rust['jobs'][job]['if'])
                output = 'rust' if job == 'coverage' else 'crates'
                self.assertIn(f"needs.changes.outputs.{output} != 'false'", rust['jobs'][job]['if'])

    def test_required_package_checks_cover_every_job(self):
        for name in PACKAGES:
            with self.subTest(workflow=name):
                workflow = WORKFLOWS[name]
                self.assertNotIn('paths', workflow['on']['pull_request'] or {})
                jobs = workflow['jobs']
                gate = jobs[f'{name}-ok']
                self.assertEqual(set(gate['needs']), set(jobs) - {'publish', f'{name}-ok'})
                # Runs after a failure or cancellation; skipped only for unrelated changes.
                self.assertIn('always()', gate['if'])
                self.assertIn("needs.plan.outputs.run != 'false'", gate['if'])
                self.assertIn("steps.filter.outputs.run != 'false'", jobs['plan']['outputs']['run'])
                for job, definition in jobs.items():
                    needs = definition.get('needs', [])
                    if job != 'plan':
                        self.assertTrue(needs, (name, job))

    def test_required_check_script(self):
        # Use the variable wired to all dependency results, regardless of its name.
        joined = re.compile(r"\$\{\{\s*join\(\s*needs\.\*\.result\s*,\s*' '\s*\)\s*\}\}")
        for name in PACKAGES:
            with self.subTest(workflow=name):
                gate = WORKFLOWS[name]['jobs'][f'{name}-ok']
                inputs = [(step, key) for step in gate['steps']
                          for key, value in step.get('env', {}).items() if joined.fullmatch(value)]
                self.assertEqual(len(inputs), 1)
                step, variable = inputs[0]
                self.assertNotIn('if', step)
                for definition in (gate, step):
                    self.assertEqual(definition.get('continue-on-error', 'false'), 'false')

                count = len(gate['needs'])
                cases = {' '.join(['success'] * count): 0, 'success': 0, 'success skipped': 0, 'success failure skipped': 1,
                         'cancelled success': 1, 'failure': 1}
                # GitHub doesn't guarantee the order of needs.*.result.
                for index in range(count):
                    results = ['success'] * count
                    for status in ('skipped', 'failure', 'cancelled'):
                        results[index] = status
                        cases[' '.join(results)] = 0 if status == 'skipped' else 1
                for results, code in cases.items():
                    with self.subTest(results=results):
                        done = subprocess.run(['bash', '-e', '-c', step['run']], env={variable: results},
                                              capture_output=True, timeout=5)
                        self.assertEqual(done.returncode, code, done.stderr)

    def test_every_job_has_a_time_limit(self):
        for name, workflow in WORKFLOWS.items():
            for job, definition in workflow['jobs'].items():
                self.assertLessEqual(int(definition.get('timeout-minutes', 999)), 60, (name, job))

    def test_rust_steps_run_for_every_crate_input(self):
        rust = WORKFLOWS['rust']['jobs']
        self.assertIn("steps.filter.outputs.crates != 'false'", rust['changes']['outputs']['crates'])
        crates = job_filters(WORKFLOWS['rust'], 'changes')['crates']
        for path in crates:
            sample = path.replace('**', 'file').replace('*', 'x')
            self.assertIn('rust', selected(sample), path)
        for path in ['fatoora-core/src/api.rs', 'fatoora-core/tests/csr.rs', 'fatoora-cli/src/main.rs',
                     'docs/assets/examples/certificate.pem', 'docs/assets/examples/rust/external-signing.rs',
                     'docs/assets/examples/sdk/rust/axum.rs', 'docs/assets/examples/journey/rust/src/main.rs',
                     'docs/assets/examples/journey/input.json']:
            self.assertTrue(included(path, crates), path)
        for path in ['scripts/build_js.py', 'bindings/js/package.json', 'bindings/c/fatoora.h',
                     'docs/assets/examples/sdk/python/main.py', 'docs/assets/examples/journey/java/pom.xml']:
            self.assertFalse(included(path, crates), path)

    def test_full_matrix_runs_before_every_publication(self):
        for name in ('dart', 'kotlin', 'dotnet'):
            with self.subTest(workflow=name):
                workflow = WORKFLOWS[name]
                self.assertIn('schedule', workflow['on'])
                # Only a push to main or an explicit 'false' from the filter is light.
                full = workflow['jobs']['plan']['outputs']['full']
                self.assertIn("steps.filter.outputs.run != 'false'", full)
                self.assertIn("!(github.event_name == 'push' && github.ref == 'refs/heads/main')", full)
                self.assertIn("steps.filter.outputs.platform != 'false'", full)
                self.assertIn("startsWith(github.head_ref, 'release/')", full)
                platform = job_filters(workflow, 'plan')['platform']
                self.assertIn(f'.github/workflows/{name}.yml', platform)
                for path in platform:
                    sample = path.replace('**', 'file').replace('*', 'x')
                    self.assertIn(name, selected(sample), path)
                # Publishing waits, directly or not, for every job. A skipped
                # dependency skips its dependents, so nothing publishes untested.
                jobs = workflow['jobs']
                reached, queue = set(), ['publish']
                while queue:
                    job = queue.pop()
                    if job not in reached:
                        reached.add(job)
                        needs = jobs[job].get('needs', [])
                        queue += [needs] if isinstance(needs, str) else needs
                    if job != 'publish':
                        self.assertNotIn('always()', jobs[job].get('if', ''))
                self.assertEqual(set(jobs) - reached, {'dart': {'linux-arm', 'dart-ok'}, 'kotlin': {'android-check', 'kotlin-ok'}, 'dotnet': {'dotnet-ok'}}[name])

    def test_published_libraries_are_built_from_source_with_lto(self):
        for name, job in (('dart', 'native'), ('kotlin', 'desktop'), ('dotnet', 'native')):
            steps = WORKFLOWS[name]['jobs'][job]['steps']
            shared = [step for step in steps if step.get('uses') == './.github/actions/linux-library']
            self.assertEqual([step['if'] for step in shared], ["needs.plan.outputs.full != 'true'"], name)
        # Nothing else may use the shared library or override a release profile.
        for name, workflow in WORKFLOWS.items():
            self.assertNotIn('FATOORA_PREBUILT_LIBRARY', str(workflow))
            for job, definition in workflow['jobs'].items():
                if (name, job) != ('python', 'test-bindings'):
                    self.assertNotIn('CARGO_PROFILE', str(definition) + str(workflow.get('env')), (name, job))

    def test_shared_library_key_covers_every_rust_input(self):
        steps = yaml.load((ROOT / '.github/actions/linux-library/action.yml').read_text(), Loader=yaml.BaseLoader)['runs']['steps']
        cache, = (step for step in steps if step.get('uses', '').startswith('actions/cache@'))
        hashed = re.findall(r"'([^']+)'", cache['with']['key'])
        # Only tests compile the fixtures into the library.
        rust = [path for path in event_paths(WORKFLOWS['dart'], 'push')
                if path.startswith(('Cargo', '.cargo', 'rust-toolchain', 'fatoora-')) and 'fixtures' not in path]
        self.assertEqual(set(hashed), {*rust, '.github/actions/linux-library/action.yml'})
        miss = f"steps.{cache['id']}.outputs.cache-hit != 'true'"
        build, = (step for step in steps if 'cargo build' in step.get('run', ''))
        self.assertEqual(build['if'], miss)
        for action in ('dtolnay/rust-toolchain', 'Swatinem/rust-cache'):
            step, = (step for step in steps if step.get('uses', '').startswith(action + '@'))
            self.assertLess(steps.index(cache), steps.index(step))
            self.assertLess(steps.index(step), steps.index(build))
            self.assertEqual(step['if'], miss)

    def test_actions_are_pinned_to_commits(self):
        for path in [*(ROOT / '.github/workflows').glob('*.yml'), *(ROOT / '.github/actions').rglob('*.yml')]:
            for line in path.read_text().splitlines():
                if match := re.match(r'\s*(?:- )?uses: (.+)', line):
                    self.assertRegex(match[1], r'^(\./\S+|\S+@[0-9a-f]{40} # \S+)$', path.name)

    def test_default_token_is_read_only(self):
        # A job that needs more asks for it itself.
        for name, workflow in WORKFLOWS.items():
            self.assertEqual(workflow.get('permissions'), {'contents': 'read'}, name)

    def test_caches_are_saved_from_main_only(self):
        # Caches saved elsewhere are invisible to other branches and evict
        # shared ones. These two never run on main, so they keep their own.
        for name, workflow in WORKFLOWS.items():
            for job, definition in workflow['jobs'].items():
                for step in definition['steps']:
                    uses, inputs = step.get('uses', ''), step.get('with', {})
                    if uses.startswith('Swatinem/rust-cache@') and job not in ('semver-checks', 'smoke'):
                        self.assertEqual(inputs.get('save-if'), "${{ github.ref == 'refs/heads/main' }}", (name, job))
                    if uses.startswith(('dart-lang/setup-dart@', 'subosito/flutter-action@')):
                        self.assertEqual(inputs.get('cache'), 'false', (name, job))

    def test_publication_events_remain_unfiltered(self):
        for name in ('rust', 'python', 'javascript', 'dotnet', 'kotlin', 'release'):
            # GitHub ignores push.paths on tag pushes. Manual dispatch has no paths.
            self.assertEqual(WORKFLOWS[name]['on']['push']['tags'], ['v*'])
            self.assertNotIn('paths', WORKFLOWS[name]['on']['workflow_dispatch'] or {})
        self.assertNotIn('branches', WORKFLOWS['release']['on']['push'])

    def test_local_examples_run_before_a_release_only(self):
        job = WORKFLOWS['docs']['jobs']['local-examples']
        self.assertEqual(job['if'], "github.event_name == 'workflow_dispatch' || startsWith(github.head_ref, 'release/')")
        namespace = runpy.run_path(str(ROOT / 'scripts/check_docs_examples.py'))
        commands = [shlex.split(step['run']) for step in job['steps']
                    if 'scripts/check_docs_examples.py' in step.get('run', '')]
        self.assertEqual(len(commands), 1)
        command = commands[0]
        self.assertIn(command[0], ('python', 'python3'))
        self.assertEqual(command[1], 'scripts/check_docs_examples.py')
        args = command[2:]
        self.assertIn('--local', args)
        args.remove('--local')
        self.assertEqual(args[0], '--language')
        self.assertCountEqual(args[1:], namespace['LANGUAGES'])

    def test_docs_deploy_is_not_available_to_pull_requests(self):
        workflow = WORKFLOWS['docs']
        self.assertEqual(workflow['permissions']['contents'], 'read')
        deploy = workflow['jobs']['deploy']
        self.assertEqual(deploy['needs'], 'validate')
        self.assertIn("github.ref == 'refs/heads/main'", deploy['if'])
        self.assertIn("github.event_name != 'pull_request'", deploy['if'])
        self.assertEqual(deploy['permissions']['contents'], 'write')


if __name__ == '__main__':
    unittest.main()
