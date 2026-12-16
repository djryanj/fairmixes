// The footer credits fairmixes (linking to its source, which AGPL section 13 wants a network
// user to be able to find) and still credits Faircamp, which this project is a fork of.
import { before, after, describe, it } from 'node:test';
import assert from 'node:assert/strict';
import { writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { makeCatalog, removeDir, tone } from '../lib/fixtures.mjs';
import { buildSite, createOutVolume, readBuildFile, removeVolume } from '../lib/site.mjs';
import { BUILDER_IMAGE, dockerOk } from '../lib/docker.mjs';

const REPO = 'https://github.com/djryanj/fairmixes';

describe('the footer signature', () => {
  let catalog, volume, html;

  before(() => {
    catalog = makeCatalog();
    volume = createOutVolume();
    tone(catalog, 'Mix.mp3');
    assert.equal(buildSite({ catalog, volume }).code, 0);
    html = readBuildFile(volume, 'mix/index.html');
  });

  after(() => {
    removeDir(catalog);
    removeVolume(volume);
  });

  it('links fairmixes to its repository', () => {
    assert.match(html, new RegExp(`<span class="faircamp_signature">\\s*<a href="${REPO}"[^>]*>[\\s\\S]*?<span>fairmixes</span>`));
  });

  it('does not show the Faircamp logo or name in the fairmixes link', () => {
    const link = html.match(/<span class="faircamp_signature">\s*(<a [\s\S]*?<\/a>)/)[1];
    assert.doesNotMatch(link, /Faircamp/);
  });

  it('still credits Faircamp, linked to its home', () => {
    assert.match(html, /<a class="based_on"[^>]*href="https:\/\/faircamp\.org"[^>]*>[^<]*Faircamp/);
  });
});

describe('disabling the signature', () => {
  let catalog, volume, html;

  before(() => {
    catalog = makeCatalog();
    volume = createOutVolume();
    tone(catalog, 'Mix.mp3');
    writeFileSync(join(catalog, 'site.eno'), 'title: T\nbase_url: https://example.test/\ndisable_faircamp_signature\n');
    assert.equal(buildSite({ catalog, volume }).code, 0);
    html = readBuildFile(volume, 'mix/index.html');
  });

  after(() => {
    removeDir(catalog);
    removeVolume(volume);
  });

  it('removes both the fairmixes and the Faircamp credit', () => {
    assert.doesNotMatch(html, /faircamp_signature|based_on/);
  });
});

describe('the version banner', () => {
  // The build log starts with it, so it is how an operator tells which software built the site.
  const banner = dockerOk(['run', '--rm', '--entrypoint', 'faircamp', BUILDER_IMAGE, '--version']).stdout.trim();

  it('names fairmixes and the Faircamp version it is based on', () => {
    assert.match(banner, /^fairmixes \S+, based on Faircamp \d+\.\d+\.\d+ /);
  });

  it('has a revision, not "unknown revision"', () => {
    assert.doesNotMatch(banner, /unknown/);
  });
});

describe('the generator tag', () => {
  it('credits Faircamp and says which fairmixes revision made the site', () => {
    const catalog = makeCatalog();
    const volume = createOutVolume();
    try {
      tone(catalog, 'Mix.mp3');
      assert.equal(buildSite({ catalog, volume }).code, 0);
      const html = readBuildFile(volume, 'mix/index.html');
      assert.match(html, /<meta name="generator" content="Faircamp \d+\.\d+\.\d+ \(fairmixes \S+\)">/);
    } finally {
      removeDir(catalog);
      removeVolume(volume);
    }
  });
});
