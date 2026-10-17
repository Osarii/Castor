import test from 'node:test';
import assert from 'node:assert/strict';
import { mkdtempSync, readFileSync, readdirSync, realpathSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { LiveProjects } from './live-projects.mjs';
import { createSafeGit, repositoryIdentity } from '../src/safe-git.mjs';
import { provisionWorktree } from '../src/git-worktrees.mjs';

test('live projects create clean disposable repos and independent task worktrees', t => {
  const data = realpathSync(mkdtempSync(join(tmpdir(), 'orchestor-live-project-')));
  t.after(() => rmSync(data, { recursive: true, force: true }));
  const projects = new LiveProjects(data);
  const project = projects.create('Task manager test');
  const git = createSafeGit(repositoryIdentity({ repo: project.repoPath }));
  const baseSha = git.run(['rev-parse', 'HEAD']).trim();
  const first = provisionWorktree({ repo: project.repoPath, disposableRoot: project.root, worktreeRoot: project.worktreeRoot, taskId: 'task-one', baseSha });
  const second = provisionWorktree({ repo: project.repoPath, disposableRoot: project.root, worktreeRoot: project.worktreeRoot, taskId: 'task-two', baseSha });
  writeFileSync(join(first.path, 'src.js'), 'export const value = 1;\n');
  assert.notEqual(first.path, second.path);
  assert.equal(readFileSync(join(project.repoPath, 'README.md'), 'utf8').includes('Task manager test'), true);
  assert.equal(git.run(['status', '--porcelain']).trim(), '');
  assert.equal(projects.list().find(item => item.id === project.id)?.status, 'AVAILABLE');
});

// SI-09 (R-F2d) statically forbids starting Git outside safe-git; this pins the bootstrap that replaced it: no Git templates are copied in.
test('live projects bootstrap the repository without running Git outside safe-git', t => {
  const data = realpathSync(mkdtempSync(join(tmpdir(), 'orchestor-live-project-')));
  t.after(() => rmSync(data, { recursive: true, force: true }));
  const project = new LiveProjects(data).create('Bootstrap test');
  const gitDir = join(project.repoPath, '.git');
  assert.deepEqual(readdirSync(gitDir).filter(name => ['hooks', 'description', 'info'].includes(name)), []);
  assert.equal(readFileSync(join(gitDir, 'HEAD'), 'utf8'), 'ref: refs/heads/main\n');
  const git = createSafeGit(repositoryIdentity({ repo: project.repoPath }));
  assert.equal(git.run(['rev-parse', '--abbrev-ref', 'HEAD']).trim(), 'main');
  assert.equal(git.run(['log', '--format=%s']).trim(), 'Initialize disposable task project');
  assert.deepEqual(git.run(['ls-files']).trim().split('\n'), ['.gitignore', '.orchestor-disposable', 'README.md', 'package.json']);
  assert.equal(git.run(['status', '--porcelain']).trim(), '');
});
