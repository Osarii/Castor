const { Buffer } = require('node:buffer');

const PLATFORMS = ['windows-x86_64', 'darwin-aarch64', 'darwin-x86_64'];

/** Resolve the authenticated draft rather than trusting cross-job numeric outputs. */
async function publishRelease({ github, core, version }) {
  const clean = String(version ?? '').replace(/^v/, '');
  if (!/^0\.1\.\d+$/.test(clean)) throw new Error('La versión debe tener formato 0.1.N');
  const tag = `v${clean}`;
  const repository = { owner: 'Osarii', repo: 'releases' };
  const releases = await github.paginate(github.rest.repos.listReleases, {
    ...repository, per_page: 100,
  });
  const matches = releases.filter(release => release.tag_name === tag);
  if (matches.length !== 1) throw new Error(`Se esperaba un único release ${tag}; se encontraron ${matches.length}`);
  const release = matches[0];
  if (!release.draft) {
    core.info(`${tag} ya está publicado; se conserva sin cambios.`);
    return { status: 'already-published', version: clean };
  }
  if (!Number.isSafeInteger(release.id) || release.id <= 0) throw new Error('GitHub devolvió un ID de release inválido');
  const patch = Number(clean.split('.')[2]);
  if (releases.some(r => !r.draft && !r.prerelease && /^v?0\.1\.\d+$/.test(r.tag_name)
    && Number(r.tag_name.split('.').at(-1)) > patch)) {
    throw new Error('Ya existe una versión publicada más reciente; no se retrocede Latest');
  }
  const assets = await github.paginate(github.rest.repos.listReleaseAssets, {
    ...repository, release_id: release.id, per_page: 100,
  });
  const manifestAsset = assets.find(asset => asset.name === 'latest.json');
  if (!manifestAsset || manifestAsset.state !== 'uploaded' || manifestAsset.size <= 0) {
    throw new Error(`Falta latest.json completo en ${tag}; revisa createUpdaterArtifacts y las firmas de las tres compilaciones`);
  }
  const response = await github.rest.repos.getReleaseAsset({
    ...repository, asset_id: manifestAsset.id,
    headers: { accept: 'application/octet-stream' },
  });
  const data = response.data;
  let text;
  if (typeof data === 'string') text = data;
  else if (data instanceof ArrayBuffer) text = Buffer.from(data).toString('utf8');
  else if (ArrayBuffer.isView(data)) text = Buffer.from(data.buffer, data.byteOffset, data.byteLength).toString('utf8');
  else if (!data || typeof data !== 'object' || !data.version || !data.platforms) {
    throw new Error('GitHub no devolvió el contenido de latest.json');
  }
  const manifest = text === undefined ? data : JSON.parse(text);
  if (manifest.version !== clean) throw new Error(`latest.json no corresponde a ${tag}`);
  for (const platform of PLATFORMS) {
    const entry = manifest.platforms?.[platform];
    if (!entry || typeof entry.signature !== 'string' || !entry.signature.trim()) {
      throw new Error(`Falta la plataforma ${platform} o su firma en latest.json`);
    }
  }
  // Validate all variants too, so no updater points at a missing/foreign asset.
  for (const [platform, entry] of Object.entries(manifest.platforms)) {
    if (typeof entry.signature !== 'string' || !entry.signature.trim()) throw new Error(`Falta la firma de ${platform}`);
    const url = new URL(entry.url);
    const prefix = `/Osarii/releases/releases/download/${tag}/`;
    if (url.origin !== 'https://github.com' || url.username || url.password || url.search || url.hash
      || !url.pathname.startsWith(prefix)) throw new Error(`URL de actualización inválida para ${platform}`);
    const name = decodeURIComponent(url.pathname.slice(prefix.length));
    if (!assets.some(asset => asset.name === name && asset.state === 'uploaded' && asset.size > 0)) {
      throw new Error(`Falta el instalador de ${platform}: ${name}`);
    }
  }
  core.info(`${tag}: manifiesto, plataformas y firmas presentes. Publicando el borrador ${release.id}.`);
  const published = await github.rest.repos.updateRelease({
    ...repository, release_id: release.id, draft: false, prerelease: false, make_latest: 'true',
  });
  if (published.data.draft || published.data.tag_name !== tag) throw new Error('GitHub no confirmó la publicación esperada');
  core.info(`${tag} publicado oficialmente en Osarii/releases.`);
  return { status: 'published', version: clean };
}
module.exports = { publishRelease };
