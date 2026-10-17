import { randomUUID } from 'node:crypto';
import { existsSync, mkdirSync, readdirSync, writeFileSync } from 'node:fs';
import { join, resolve } from 'node:path';
import { repositoryIdentity, createSafeGit } from '../src/safe-git.mjs';

const MARKER = 'orchestor-disposable-v1\n';
const inside = (root, path) => path.startsWith(`${root}/`);

// Writes the metadata `git init` would, minus templates (gitrepository-layout), so no Git process runs outside safe-git (SI-09).
function initRepository(repoPath) {
  const gitDir = join(repoPath, '.git');
  mkdirSync(gitDir, { mode: 0o700 });
  for (const dir of ['objects', 'refs', 'refs/heads', 'refs/tags']) mkdirSync(join(gitDir, dir), { mode: 0o700 });
  // `git init` probes these: README.md already exists, so a case-insensitive filesystem also resolves readme.md.
  const probed = `${existsSync(join(repoPath, 'readme.md')) ? '\tignorecase = true\n' : ''}${process.platform === 'darwin' ? '\tprecomposeunicode = true\n' : ''}`;
  writeFileSync(join(gitDir, 'config'), `[core]\n\trepositoryformatversion = 0\n\tfilemode = true\n\tbare = false\n\tlogallrefupdates = true\n${probed}`, { mode: 0o600, flag: 'wx' });
  writeFileSync(join(gitDir, 'HEAD'), 'ref: refs/heads/main\n', { mode: 0o600, flag: 'wx' });
}

export class LiveProjects {
  constructor(dataDir) { this.root = resolve(dataDir, 'live-projects'); mkdirSync(this.root, { recursive: true, mode: 0o700 }); }

  get(id) {
    if (typeof id !== 'string' || !/^project-[0-9a-f-]{36}$/.test(id)) throw new Error('PROJECT_NOT_FOUND');
    const root = join(this.root, id), repoPath = join(root, 'repo'), worktreeRoot = join(root, 'worktrees');
    if (!inside(this.root, repoPath) || !existsSync(join(repoPath, '.orchestor-disposable'))) throw new Error('PROJECT_NOT_FOUND');
    const git = createSafeGit(repositoryIdentity({ repo: repoPath }));
    if (git.run(['status', '--porcelain']).trim() || git.run(['remote']).trim()) throw new Error('PROJECT_NOT_CLEAN');
    return { id, root, repoPath, worktreeRoot, label: id, head: git.run(['rev-parse', 'HEAD']).trim(), status: 'AVAILABLE' };
  }

  list() {
    return readdirSync(this.root, { withFileTypes: true }).filter(entry => entry.isDirectory() && /^project-[0-9a-f-]{36}$/.test(entry.name)).flatMap(entry => {
      try { const project = this.get(entry.name); return [{ id: project.id, label: project.label, status: project.status, repo_root: project.repoPath, head: project.head }]; }
      catch (error) { return [{ id: entry.name, label: entry.name, status: 'UNAVAILABLE', reason: error.message }]; }
    });
  }

  create(name) {
    if (typeof name !== 'string' || !name.trim() || name.length > 64 || /[\x00-\x1f\x7f]/.test(name)) throw new Error('PROJECT_NAME_INVALID');
    const id = `project-${randomUUID()}`, root = join(this.root, id), repoPath = join(root, 'repo');
    mkdirSync(repoPath, { recursive: true, mode: 0o700 }); mkdirSync(join(root, 'worktrees'), { mode: 0o700 });
    writeFileSync(join(repoPath, '.orchestor-disposable'), MARKER, { mode: 0o600 });
    writeFileSync(join(repoPath, '.gitignore'), 'node_modules/\n', { mode: 0o600 });
    writeFileSync(join(repoPath, 'package.json'), JSON.stringify({ name: 'orchestor-disposable-task', private: true, type: 'module', scripts: { test: 'node --test' } }, null, 2) + '\n', { mode: 0o600 });
    writeFileSync(join(repoPath, 'README.md'), `# ${name.trim()}\n\nDisposable ORCHESTOR task project. Tests run with \`npm test\`.\n`, { mode: 0o600 });
    try { initRepository(repoPath); } catch { throw new Error('PROJECT_GIT_INIT_FAILED'); }
    const git = createSafeGit(repositoryIdentity({ repo: repoPath }));
    git.run(['add', '--', '.']); git.run(['commit', '-m', 'Initialize disposable task project'], { config: { 'user.name': 'ORCHESTOR', 'user.email': 'orchestor@localhost' } });
    return this.get(id);
  }
}
