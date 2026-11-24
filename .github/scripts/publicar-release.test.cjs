const { test } = require('node:test');
const assert = require('node:assert/strict');
const { publishRelease } = require('./publicar-release.cjs');

function fixture() {
  const manifest = { version: '0.1.8', platforms: {} };
  const assets = [{ id: 10, name: 'latest.json', state: 'uploaded', size: 1000 }];
  for (const [platform, name] of Object.entries({
    'windows-x86_64': 'Castor_0.1.8_x64-setup.exe',
    'darwin-aarch64': 'Castor_aarch64.app.tar.gz',
    'darwin-x86_64': 'Castor_x64.app.tar.gz',
  })) {
    manifest.platforms[platform] = { signature: 'test-signature', url: `https://github.com/Osarii/releases/releases/download/v0.1.8/${name}` };
    assets.push({ id: assets.length + 10, name, size: 100, state: 'uploaded' });
  }
  const releases = [{ id: 42, tag_name: 'v0.1.8', draft: true }];
  const updates = [];
  const repos = {
    listReleases() {}, listReleaseAssets() {},
    async getReleaseAsset() { return { data: Buffer.from(JSON.stringify(manifest)) }; },
    async updateRelease(args) { updates.push(args); return { data: { draft: false, tag_name: 'v0.1.8' } }; },
  };
  const github = { rest: { repos }, paginate: async (method) => method === repos.listReleases ? releases : assets };
  return { manifest, assets, releases, updates, repos, options: { github, core: { info() {} }, version: '0.1.8' } };
}

test('publica por versión con el ID real y marca Latest tras validar las tres plataformas', async () => {
  const f = fixture();
  assert.deepEqual(await publishRelease(f.options), { status: 'published', version: '0.1.8' });
  assert.deepEqual(f.updates, [{ owner: 'Osarii', repo: 'releases', release_id: 42, draft: false, prerelease: false, make_latest: 'true' }]);
});

test('acepta JSON ya decodificado por Octokit', async () => {
  const f = fixture();
  f.repos.getReleaseAsset = async () => ({ data: f.manifest });
  await publishRelease(f.options);
  assert.equal(f.updates.length, 1);
});

test('conserva los releases ya publicados sin escribirlos', async () => {
  const f = fixture(); f.releases[0].draft = false;
  assert.equal((await publishRelease(f.options)).status, 'already-published');
  assert.equal(f.updates.length, 0);
});

for (const [name, change, error] of [
  ['borrador ausente', f => f.releases.length = 0, /único release/],
  ['borrador ambiguo', f => f.releases.push({ ...f.releases[0], id: 43 }), /único release/],
  ['ID inválido', f => f.releases[0].id = 0, /ID de release inválido/],
  ['versión anterior', f => f.releases.push({ id: 50, tag_name: 'v0.1.9', draft: false }), /más reciente/],
  ['sin manifiesto', f => f.assets.shift(), /Falta latest.json/],
  ['carga incompleta', f => f.assets[0].state = 'new', /Falta latest.json/],
  ['versión incorrecta', f => f.manifest.version = '0.1.7', /no corresponde/],
  ['plataforma ausente', f => delete f.manifest.platforms['darwin-x86_64'], /Falta la plataforma/],
  ['sin firma', f => f.manifest.platforms['windows-x86_64'].signature = '', /su firma/],
  ['instalador ausente', f => f.assets.pop(), /Falta el instalador/],
  ['URL de otra versión', f => f.manifest.platforms['windows-x86_64'].url = 'https://github.com/Osarii/releases/releases/download/v0.1.7/Castor.exe', /URL de actualización inválida/],
  ['JSON inválido', f => f.repos.getReleaseAsset = async () => ({ data: '{' }), /JSON/],
]) {
  test(`no publica: ${name}`, async () => {
    const f = fixture(); change(f);
    await assert.rejects(() => publishRelease(f.options), error);
    assert.equal(f.updates.length, 0);
  });
}

test('rechaza versiones inválidas antes de acceder a GitHub', async () => {
  const f = fixture(); f.options.version = '';
  await assert.rejects(() => publishRelease(f.options), /formato/);
  assert.equal(f.updates.length, 0);
});
