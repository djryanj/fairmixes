// The site stays whole while the builder rebuilds it, which it does every few minutes. Faircamp
// empties its build directory before it writes, so building in place made every page, and every
// stream in flight, disappear for the length of the build.
import { before, after, describe, it } from 'node:test';
import assert from 'node:assert/strict';
import { makeCatalog, removeDir, tone } from '../lib/fixtures.mjs';
import { buildSite, createOutVolume, removeVolume, listBuild, inVolume } from '../lib/site.mjs';
import { BUILDER_IMAGE, docker, dockerOk } from '../lib/docker.mjs';

describe('rebuilding a published site', () => {
  let catalog, volume;

  before(() => {
    catalog = makeCatalog();
    volume = createOutVolume();
    for (const name of ['Alpha', 'Beta', 'Gamma']) tone(catalog, `${name} Mix.mp3`, { seconds: 120, title: name });
    assert.equal(buildSite({ catalog, volume }).code, 0);
  });

  after(() => {
    removeDir(catalog);
    removeVolume(volume);
  });

  it('never has a moment without its home page', () => {
    // A reader that checks as fast as it can for the whole length of the second build.
    const watcher = dockerOk(['run', '-d', '--user', '0', '--entrypoint', 'sh',
      '--mount', `type=volume,src=${volume},dst=/out,readonly`, BUILDER_IMAGE, '-c',
      'while true; do [ -f /out/build/index.html ] || echo MISSING; done']).stdout.trim();

    try {
      assert.equal(buildSite({ catalog, volume }).code, 0);
    } finally {
      docker(['stop', '-t', '0', watcher]);
    }

    const output = docker(['logs', watcher]);
    docker(['rm', '-f', watcher]);
    const missing = (output.stdout + output.stderr).split('\n').filter(line => line === 'MISSING').length;
    assert.equal(missing, 0, `the home page was missing in ${missing} checks`);
  });

  it('keeps exactly the previous version besides the current one, so a stream that began before the switch can finish', () => {
    assert.equal(buildSite({ catalog, volume }).code, 0);
    assert.equal(inVolume(volume, 'test "$(ls -d /out/site-* | wc -l)" = 2 && echo yes').trim(), 'yes');
  });

  it('leaves no half-built copy in what is published', () => {
    assert.ok(!inVolume(volume, 'ls /out').split('\n').includes('build.link'));
    assert.ok(listBuild(volume).includes('./index.html'));
  });
});
