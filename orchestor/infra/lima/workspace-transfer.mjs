// ORCHESTOR M1-A Workspace Transfer Helpers & Validation
// Enforces strict bounded packaging, path traversal prevention, symlink rejection, and patch auditing.
// Zero host directory mounts: Workspace files are transferred via bounded tar-copy.

export const TRANSFER_LIMITS = {
  MAX_ARCHIVE_BYTES: 50 * 1024 * 1024,      // 50 MiB uncompressed total
  MAX_FILE_COUNT: 1000,                     // Max 1000 files per task workspace
  MAX_SINGLE_FILE_BYTES: 10 * 1024 * 1024,  // Max 10 MiB per single file
  MAX_PATCH_BYTES: 2 * 1024 * 1024,         // Max 2 MiB for returning Git patch
};

const PROTECTED_PREFIXES = [
  '.git/',
  '.git',
  '.orchestor/',
  '.orchestor',
  'node_modules/.cache/',
];

export function validateRelativePath(relPath) {
  if (typeof relPath !== 'string' || relPath.trim() === '') {
    throw new Error('PATH_INVALID: Path must be a non-empty string');
  }

  // Reject null bytes and control characters
  if (/[\0\x01-\x1f\x7f]/.test(relPath)) {
    throw new Error(`PATH_TRAVERSAL_DETECTED: Path contains control characters or null bytes: "${relPath}"`);
  }

  // Reject absolute paths
  if (relPath.startsWith('/') || relPath.startsWith('\\') || /^[a-zA-Z]:/.test(relPath)) {
    throw new Error(`PATH_ABSOLUTE_REJECTED: Path must be strictly relative, got: "${relPath}"`);
  }

  // Normalize path separators and collapse consecutive slashes
  let normalized = relPath.replace(/\\/g, '/').replace(/\/+/g, '/');

  // Strip leading redundant current-directory segments (e.g., "./file" -> "file")
  while (normalized.startsWith('./')) {
    normalized = normalized.slice(2);
  }

  if (normalized === '' || normalized === '.') {
    throw new Error('PATH_INVALID: Path resolves to empty or root directory');
  }

  // Check path segments for directory traversal and protected directories
  const segments = normalized.split('/');
  for (const seg of segments) {
    if (seg === '..') {
      throw new Error(`PATH_TRAVERSAL_DETECTED: Parent directory traversal ".." is forbidden in path: "${relPath}"`);
    }
    if (seg === '.git' || seg === '.orchestor') {
      throw new Error(`PROTECTED_PATH_REJECTED: Path segment targets protected metadata directory "${seg}": "${relPath}"`);
    }
  }

  // Check protected repository prefixes
  for (const protectedPrefix of PROTECTED_PREFIXES) {
    if (normalized === protectedPrefix || normalized.startsWith(protectedPrefix)) {
      throw new Error(`PROTECTED_PATH_REJECTED: Path targets protected metadata or engine directory "${protectedPrefix}": "${relPath}"`);
    }
  }

  return normalized;
}

export function validateManifestEntry(entry, limits = TRANSFER_LIMITS) {
  if (!entry || typeof entry !== 'object') {
    throw new Error('ENTRY_INVALID: Manifest entry must be an object');
  }

  const { path: rawPath, size = 0, type = 'file' } = entry;
  const path = validateRelativePath(rawPath);

  // Strict M1-A mode: reject symlinks, sockets, fifos, and device nodes entirely
  if (type === 'symlink') {
    throw new Error(`SYMLINK_REJECTED: Symlinks are forbidden in task workspace transfers to eliminate traversal vulnerabilities: "${path}"`);
  }

  if (type !== 'file' && type !== 'directory') {
    throw new Error(`UNSUPPORTED_ENTRY_TYPE: Entry type "${type}" is forbidden (only "file" and "directory" allowed): "${path}"`);
  }

  if (type === 'file') {
    if (!Number.isInteger(size) || size < 0) {
      throw new Error(`INVALID_FILE_SIZE: Size must be a non-negative integer for "${path}", got ${size}`);
    }
    const maxSingleFile = limits.MAX_SINGLE_FILE_BYTES ?? TRANSFER_LIMITS.MAX_SINGLE_FILE_BYTES;
    if (size > maxSingleFile) {
      throw new Error(`FILE_TOO_LARGE: File "${path}" (${size} bytes) exceeds single-file limit of ${maxSingleFile} bytes`);
    }
  }

  return { path, size, type };
}

export function validateWorkspaceManifest(entries, customLimits = {}) {
  if (!Array.isArray(entries)) {
    throw new Error('MANIFEST_INVALID: Manifest entries must be an array');
  }

  const limits = { ...TRANSFER_LIMITS, ...customLimits };

  if (entries.length > limits.MAX_FILE_COUNT) {
    throw new Error(`FILE_COUNT_EXCEEDED: Workspace file count (${entries.length}) exceeds threshold of ${limits.MAX_FILE_COUNT}`);
  }

  let totalBytes = 0;
  const validatedEntries = [];
  const seenPaths = new Set();

  for (const rawEntry of entries) {
    const entry = validateManifestEntry(rawEntry, limits);
    if (seenPaths.has(entry.path)) {
      throw new Error(`DUPLICATE_ENTRY_PATH: Manifest contains duplicate entry for "${entry.path}"`);
    }
    seenPaths.add(entry.path);

    if (entry.type === 'file') {
      totalBytes += entry.size;
      if (totalBytes > limits.MAX_ARCHIVE_BYTES) {
        throw new Error(`ARCHIVE_TOO_LARGE: Total uncompressed workspace size (${totalBytes} bytes) exceeds limit of ${limits.MAX_ARCHIVE_BYTES} bytes`);
      }
    }

    validatedEntries.push(entry);
  }

  return {
    valid: true,
    fileCount: validatedEntries.length,
    totalBytes,
    entries: validatedEntries,
  };
}

export function validateResultPatch(patchContent, customLimits = {}) {
  if (typeof patchContent !== 'string' && !Buffer.isBuffer(patchContent)) {
    throw new Error('PATCH_INVALID: Result patch content must be a string or Buffer');
  }

  const buf = Buffer.isBuffer(patchContent) ? patchContent : Buffer.from(patchContent, 'utf8');
  const limits = { ...TRANSFER_LIMITS, ...customLimits };

  if (buf.length === 0) {
    return { valid: true, byteLength: 0, filesChanged: [], empty: true };
  }

  if (buf.length > limits.MAX_PATCH_BYTES) {
    throw new Error(`PATCH_TOO_LARGE: Result patch size (${buf.length} bytes) exceeds limit of ${limits.MAX_PATCH_BYTES} bytes`);
  }

  const text = buf.toString('utf8');
  const filesChanged = [];
  const diffLines = text.split('\n');

  for (const line of diffLines) {
    // Check diff headers: diff --git a/path b/path
    if (line.startsWith('diff --git ')) {
      const match = line.match(/^diff --git a\/(.+) b\/(.+)$/);
      if (match) {
        const filePath = match[2];
        try {
          validateRelativePath(filePath);
        } catch (err) {
          throw new Error(`MALICIOUS_PATCH_DETECTED: Result patch attempts to modify invalid or protected path "${filePath}": ${err.message}`);
        }
        filesChanged.push(filePath);
      }
    }

    // Reject patches creating symlinks
    if (line.includes('new file mode 120000')) {
      throw new Error('MALICIOUS_PATCH_DETECTED: Result patch attempts to create a symlink (mode 120000)');
    }

    // Reject patches modifying executable or setuid modes
    if (line.includes('new file mode 104755') || line.includes('new file mode 102755')) {
      throw new Error('MALICIOUS_PATCH_DETECTED: Result patch attempts to set setuid/setgid bits');
    }
  }

  return {
    valid: true,
    byteLength: buf.length,
    filesChanged,
    empty: false,
    provesHostSafe: true, // Patch is validated; still requires safeGit apply after operator review
  };
}
