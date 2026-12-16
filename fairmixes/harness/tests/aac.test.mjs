// AAC (.m4a) input and output. Stock Faircamp 2.0.2 publishes an .m4a as a release with no tracks
// and no error; these tests are the behaviour we want instead.
import { before, after, describe, it } from 'node:test';
import assert from 'node:assert/strict';
import { writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { makeCatalog, removeDir, tone } from '../lib/fixtures.mjs';
import {
  buildSite, countInHead, createOutVolume, listBuild, probe, readBuildFile, removeVolume,
  startWeb, treeDigest, waitForWeb
} from '../lib/site.mjs';

const under = (files, mix, dir, extension) =>
  files.filter(f => f.startsWith(`./${mix}/${dir}/`) && f.endsWith(extension));

describe('AAC and ALAC .m4a input', () => {
  let catalog, volume, built;

  before(() => {
    catalog = makeCatalog();
    volume = createOutVolume();
    tone(catalog, 'Aac Mix.m4a', { seconds: 5, title: 'Aac Title' });
    tone(catalog, 'Alac Mix.m4a', { seconds: 5, title: 'Alac Title', codec: 'alac' });
    built = buildSite({ catalog, volume, env: { DOWNLOAD_FORMATS: 'aac original' } });
  });

  after(() => {
    removeDir(catalog);
    removeVolume(volume);
  });

  it('builds', () => {
    assert.equal(built.code, 0, built.stdout + built.stderr);
    assert.doesNotMatch(built.stdout, /\b0 tracks/);
  });

  for (const [mix, title] of [['aac-mix', 'Aac Title'], ['alac-mix', 'Alac Title']]) {
    it(`${mix}: streams Opus and MP3, and offers the original .m4a`, () => {
      const files = listBuild(volume);
      assert.equal(under(files, mix, 'opus-96', '.opus').length, 1, 'opus');
      assert.equal(under(files, mix, 'mp3-v5', '.mp3').length, 1, 'mp3');
      assert.equal(under(files, mix, 'original', '.m4a').length, 1, 'original');
    });

    it(`${mix}: takes its title from the tags and its duration from the audio`, () => {
      const page = readBuildFile(volume, `${mix}/index.html`);
      assert.match(page, new RegExp(title));
      const duration = Number(page.match(/data-duration="([\d.]+)"/)[1]);
      assert.ok(Math.abs(duration - 5) < 0.5, `duration ${duration}`);
    });

    it(`${mix}: labels the original with its real codec`, () => {
      const downloads = listBuild(volume).find(f => f.startsWith(`./${mix}/downloads/`) && f.endsWith('index.html'));
      const page = readBuildFile(volume, downloads.slice(2));
      // Both are .m4a files; only the codec tells them apart.
      assert.match(page, mix === 'alac-mix' ? /ALAC/ : /\bAAC\b/);
    });

    it(`${mix}: draws a waveform from the decoded audio`, () => {
      assert.match(readBuildFile(volume, `${mix}/index.html`), /class="waveform"/);
    });
  }

  it('writes the AAC download as a seekable MP4 with AAC audio', () => {
    const [download] = under(listBuild(volume), 'aac-mix', 'aac', '.m4a');
    assert.ok(download, 'an AAC download exists');
    const path = download.slice(2);
    assert.match(probe(volume, path, 'stream=codec_name'), /codec_name=aac/);
    assert.match(probe(volume, path, 'format=format_name'), /mov,mp4/);
    // The index (moov) before the audio data (faststart) is what lets a browser seek in a long
    // file without downloading all of it; raw ADTS, the old output, has no index at all.
    assert.equal(countInHead(volume, path, 4096, 'moov'), 1);
  });
});

describe('streaming an .m4a as it is', () => {
  let catalog, volume, built;

  before(() => {
    catalog = makeCatalog();
    volume = createOutVolume();
    writeFileSync(join(catalog, 'site.eno'), 'title: Test\nbase_url: https://example.test/\ntrack.streaming_quality: original\n');
    tone(catalog, 'Aac Mix.m4a', { seconds: 5, title: 'Aac Title' });
    built = buildSite({ catalog, volume });
  });

  after(() => {
    removeDir(catalog);
    removeVolume(volume);
  });

  it('offers only the original, typed audio/mp4', () => {
    assert.equal(built.code, 0, built.stdout + built.stderr);
    const sources = readBuildFile(volume, 'aac-mix/index.html').match(/<source [^>]*>/g);
    assert.equal(sources.length, 1);
    assert.match(sources[0], /type="audio\/mp4"/);
    assert.equal(under(listBuild(volume), 'aac-mix', 'opus-96', '.opus').length, 0);
  });
});

describe('serving an .m4a', () => {
  let catalog, volume, web;

  before(async () => {
    catalog = makeCatalog();
    volume = createOutVolume();
    tone(catalog, 'Aac Mix.m4a', { seconds: 5, title: 'Aac Title' });
    const built = buildSite({ catalog, volume });
    assert.equal(built.code, 0, built.stdout + built.stderr);
    web = startWeb(volume);
    await waitForWeb(web.url);
  });

  after(() => {
    web?.stop();
    removeDir(catalog);
    removeVolume(volume);
  });

  it('types it audio/mp4 and answers range requests', async () => {
    const [original] = under(listBuild(volume), 'aac-mix', 'original', '.m4a');
    const url = `${web.url}/${original.slice(2).split('/').map(encodeURIComponent).join('/')}`;
    const whole = await fetch(url);
    assert.equal(whole.status, 200);
    assert.match(whole.headers.get('content-type'), /^audio\/mp4/);
    assert.equal(whole.headers.get('x-content-type-options'), 'nosniff');
    const partial = await fetch(url, { headers: { Range: 'bytes=0-99' } });
    assert.equal(partial.status, 206);
  });
});

describe('files the builder cannot read', () => {
  let catalog, volume;

  before(() => {
    catalog = makeCatalog();
    volume = createOutVolume();
    tone(catalog, 'Good Mix.m4a', { seconds: 5, title: 'Good' });
    const built = buildSite({ catalog, volume });
    assert.equal(built.code, 0, built.stdout + built.stderr);
  });

  after(() => {
    removeDir(catalog);
    removeVolume(volume);
  });

  it('fails on a broken .m4a and leaves the published site untouched', () => {
    const before = treeDigest(volume);
    writeFileSync(join(catalog, 'Broken.m4a'), 'this is not audio'.repeat(50));
    const result = buildSite({ catalog, volume });
    assert.notEqual(result.code, 0);
    assert.equal(treeDigest(volume), before);
  });

  it('fails on a raw .aac file instead of silently publishing nothing', () => {
    const before = treeDigest(volume);
    writeFileSync(join(catalog, 'Raw.aac'), 'x');
    const result = buildSite({ catalog, volume });
    assert.notEqual(result.code, 0);
    assert.match(result.stdout + result.stderr, /\.aac/);
    assert.equal(treeDigest(volume), before);
  });
});
