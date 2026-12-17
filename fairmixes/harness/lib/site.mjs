import { mkdtempSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { randomBytes } from 'node:crypto';
import { BUILDER_IMAGE, WEB_IMAGE, docker, dockerOk } from './docker.mjs';
import { removeDir } from './fixtures.mjs';

// The same restrictions as the production CronJob. Every
// test runs under them: a test that needed more would be a deployment change in disguise.
const BUILDER_RESTRICTIONS = [
  '--read-only',
  '--network', 'none',
  '--cap-drop', 'ALL',
  '--security-opt', 'no-new-privileges',
  '--user', '101:101',
  '--tmpfs', '/tmp:size=1g,uid=101,gid=101'
];

const WEB_RESTRICTIONS = [
  '--read-only',
  '--cap-drop', 'ALL',
  '--security-opt', 'no-new-privileges',
  '--tmpfs', '/tmp:size=64m,uid=101,gid=101'
];

const unique = prefix => `${prefix}-${randomBytes(4).toString('hex')}`;

// The writable output volume (build/, cache/, stage/): the only place the builder may write.
export function createOutVolume() {
  const name = unique('fairmixes-out');
  dockerOk(['volume', 'create', name]);
  dockerOk(['run', '--rm', '--user', '0', '--entrypoint', 'chown',
    '--mount', `type=volume,src=${name},dst=/out`, BUILDER_IMAGE, '101:101', '/out']);
  return name;
}

export function removeVolume(name) {
  docker(['volume', 'rm', '-f', name]);
}

export function buildSite({ catalog, volume, env = {} }) {
  const envArgs = Object.entries({ BASE_URL: 'https://example.test/', ...env })
    .flatMap(([key, value]) => ['-e', `${key}=${value}`]);

  return docker([
    'run', '--rm', ...BUILDER_RESTRICTIONS, ...envArgs,
    '--mount', `type=bind,src=${catalog},dst=/catalog,readonly`,
    '--mount', `type=volume,src=${volume},dst=/out`,
    BUILDER_IMAGE
  ]);
}

// Runs a command with the out volume mounted, for reading what the builder wrote.
export function inVolume(volume, command) {
  return dockerOk(['run', '--rm', '--user', '0', '--entrypoint', 'sh',
    '--mount', `type=volume,src=${volume},dst=/out,readonly`,
    BUILDER_IMAGE, '-c', command]).stdout;
}

export function listBuild(volume) {
  return inVolume(volume, 'cd /out/build && find . -type f | sort').split('\n').filter(Boolean);
}

export function readBuildFile(volume, path) {
  return inVolume(volume, `cat '/out/build/${path}'`);
}

// Copies the volume out to a host directory (for Playwright and for byte comparisons).
export function exportVolume(volume) {
  const dest = mkdtempSync(join(tmpdir(), 'fairmixes-export-'));
  const container = unique('fairmixes-export');
  dockerOk(['create', '--name', container,
    '--mount', `type=volume,src=${volume},dst=/out`, BUILDER_IMAGE]);
  try {
    dockerOk(['cp', `${container}:/out/.`, dest]);
  } finally {
    docker(['rm', '-f', container]);
  }
  return { dir: dest, remove: () => removeDir(dest) };
}

// The real web image, mounted the way the cluster does: the out volume appears as
// .faircamp_site under the docroot parent, read-only.
export function startWeb(volume, { port = '' } = {}) {
  const name = unique('fairmixes-web');
  dockerOk(['run', '-d', '--name', name, ...WEB_RESTRICTIONS, '-p', `127.0.0.1:${port}:8080`,
    '--mount', `type=volume,src=${volume},dst=/usr/share/nginx/html/.faircamp_site,readonly`,
    WEB_IMAGE]);
  const mapping = dockerOk(['port', name, '8080/tcp']).stdout.trim().split('\n')[0];
  const url = `http://127.0.0.1:${mapping.split(':').pop()}`;
  return {
    url,
    name,
    logs: () => docker(['logs', name]).stdout + docker(['logs', name]).stderr,
    stop: () => docker(['rm', '-f', name])
  };
}

export async function waitForWeb(url, attempts = 40) {
  for (let i = 0; i < attempts; i++) {
    try {
      await fetch(url);
      return;
    } catch {
      await new Promise(resolve => setTimeout(resolve, 250));
    }
  }
  throw new Error(`web image did not come up at ${url}`);
}

// A digest of everything published, to prove a failed build left the site untouched.
export function treeDigest(volume) {
  return inVolume(volume, "cd /out/build && find . -type f -exec sha256sum {} + | sort -k2");
}

// What ffprobe, inside the builder image, says about a file the builder wrote. Wanted keys only.
export function probe(volume, path, entries) {
  return inVolume(volume, `ffprobe -v error -show_entries ${entries} -of default=noprint_wrappers=1 '/out/build/${path}'`);
}

// How many times `needle` appears in the first `bytes` of a published file.
export function countInHead(volume, path, bytes, needle) {
  return Number(inVolume(volume, `head -c ${bytes} '/out/build/${path}' | od -An -c | tr -d ' \\n' | grep -c '${needle}' || true`).trim());
}

// The colour of the middle of an image in the build, as [r, g, b] (ffmpeg scales it to one pixel).
export function averageColor(volume, path) {
  const hex = inVolume(volume, `ffmpeg -nostdin -loglevel error -i /out/build/${path} -vf scale=1:1 -f rawvideo -pix_fmt rgb24 - | od -An -tu1`);
  return hex.trim().split(/\s+/).map(Number);
}
