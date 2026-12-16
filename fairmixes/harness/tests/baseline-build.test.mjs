// Characterization of stock Faircamp 2.0.2 as driven by build-site.sh. These pin what the fork
// depends on; they must stay green on unmodified upstream and on every upstream merge.
import { before, after, describe, it } from 'node:test';
import assert from 'node:assert/strict';
import { readdirSync, writeFileSync, rmSync } from 'node:fs';
import { join } from 'node:path';
import { makeCatalog, removeDir, tone } from '../lib/fixtures.mjs';
import {
  buildSite, createOutVolume, listBuild, readBuildFile, removeVolume, treeDigest
} from '../lib/site.mjs';

const processed = output => output.split('\n').filter(line => line.includes('[AUDIO PROCESSING]'));

describe('building loose mp3 files', () => {
  let catalog, volume, first;

  before(() => {
    catalog = makeCatalog();
    volume = createOutVolume();
    // The same title tag on both: Faircamp treats equal permalinks as fatal, so build-site.sh
    // must derive the permalink from the file name instead.
    tone(catalog, 'Alpha Mix.mp3', { title: 'Same' });
    tone(catalog, 'Beta Mix.mp3', { title: 'Same' });
    first = buildSite({ catalog, volume });
  });

  after(() => {
    removeDir(catalog);
    removeVolume(volume);
  });

  it('succeeds', () => {
    assert.equal(first.code, 0, first.stdout + first.stderr);
  });

  it('publishes one release per file, named after the file, despite equal title tags', () => {
    const files = listBuild(volume);
    assert.ok(files.includes('./alpha-mix/index.html'));
    assert.ok(files.includes('./beta-mix/index.html'));
  });

  it('streams Opus and MP3 and offers the original as a download', () => {
    const files = listBuild(volume);
    for (const mix of ['alpha-mix', 'beta-mix']) {
      assert.ok(files.some(f => f.startsWith(`./${mix}/opus-96/`) && f.endsWith('.opus')), `${mix} opus`);
      assert.ok(files.some(f => f.startsWith(`./${mix}/mp3-v5/`) && f.endsWith('.mp3')), `${mix} mp3`);
      assert.ok(files.some(f => f.startsWith(`./${mix}/original/`)), `${mix} original`);
    }
  });

  it('offers Opus first and MP3 as the fallback in the player', () => {
    const sources = readBuildFile(volume, 'alpha-mix/index.html').match(/<source [^>]*>/g);
    assert.equal(sources.length, 2);
    assert.match(sources[0], /type="audio\/ogg; codecs=opus"/);
    assert.match(sources[1], /type="audio\/mpeg"/);
  });

  it('uses BASE_URL for absolute links in the feed', () => {
    assert.match(readBuildFile(volume, 'homepage/feed.rss'), /https:\/\/example\.test\/homepage\/feed\.rss/);
  });

  it('does no audio work when nothing changed', () => {
    const again = buildSite({ catalog, volume });
    assert.equal(again.code, 0);
    assert.deepEqual(processed(again.stdout), []);
  });

  it('never writes to the catalog', () => {
    assert.deepEqual(readdirSync(catalog).sort(), ['Alpha Mix.mp3', 'Beta Mix.mp3']);
  });

  it('drops a mix whose file was removed', () => {
    rmSync(join(catalog, 'Beta Mix.mp3'));
    const result = buildSite({ catalog, volume });
    assert.equal(result.code, 0);
    const files = listBuild(volume);
    assert.ok(files.includes('./alpha-mix/index.html'));
    assert.ok(!files.some(f => f.startsWith('./beta-mix/')));
  });

  it('fails on an unreadable file and leaves the published site untouched', () => {
    const before = treeDigest(volume);
    writeFileSync(join(catalog, 'Broken.mp3'), 'this is not audio'.repeat(50));
    const result = buildSite({ catalog, volume });
    assert.notEqual(result.code, 0);
    assert.match(result.stdout + result.stderr, /error that occured while decoding an audio file/);
    assert.equal(treeDigest(volume), before);
  });
});
