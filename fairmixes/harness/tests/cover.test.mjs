// A mix loose in the catalog root carries its cover in its tags (that is where a DJ tool or a
// tagger puts it); Faircamp only reads cover.jpg / cover.png, so the builder extracts it.
import { before, after, describe, it } from 'node:test';
import assert from 'node:assert/strict';
import { utimesSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { makeCatalog, removeDir, tone, toneWithCover } from '../lib/fixtures.mjs';
import { averageColor, buildSite, createOutVolume, listBuild, removeVolume } from '../lib/site.mjs';

const coverOf = (volume, mix) =>
  listBuild(volume).find(f => f.startsWith(`./${mix}/release_`) && /_480\.(png|jpg)$/.test(f)).slice(2);

const isRed = ([r, g, b]) => r > 200 && g < 60 && b < 60;

describe('embedded cover art on loose files', () => {
  let catalog, volume, run;

  before(() => {
    catalog = makeCatalog();
    volume = createOutVolume();
    toneWithCover(catalog, 'Red Mp3.mp3', { color: 'red' });
    toneWithCover(catalog, 'Red Aac.m4a', { color: 'red' });
    tone(catalog, 'Plain.mp3');
    run = buildSite({ catalog, volume });
  });

  after(() => {
    removeDir(catalog);
    removeVolume(volume);
  });

  it('builds', () => {
    assert.equal(run.code, 0, run.stdout + run.stderr);
  });

  it('uses the picture embedded in an mp3 as the release cover', () => {
    assert.ok(isRed(averageColor(volume, coverOf(volume, 'red-mp3'))));
  });

  it('uses the picture embedded in an m4a as the release cover', () => {
    assert.ok(isRed(averageColor(volume, coverOf(volume, 'red-aac'))));
  });

  it('leaves a file without a picture on the generated cover', () => {
    assert.ok(!isRed(averageColor(volume, coverOf(volume, 'plain'))));
  });
});

describe('a cover the picture no longer matches', () => {
  let catalog, volume;

  before(() => {
    catalog = makeCatalog();
    volume = createOutVolume();
  });

  after(() => {
    removeDir(catalog);
    removeVolume(volume);
  });

  it('is replaced when the file changes, and dropped when the new file has none', () => {
    toneWithCover(catalog, 'Mix.mp3', { color: 'red' });
    assert.equal(buildSite({ catalog, volume }).code, 0);
    assert.ok(isRed(averageColor(volume, coverOf(volume, 'mix'))));

    tone(catalog, 'Mix.mp3');
    // The builder tells a changed file by its modification time in whole seconds, and a test can write
    // both versions within one second.
    const later = new Date(Date.now() + 60_000);
    utimesSync(join(catalog, 'Mix.mp3'), later, later);
    assert.equal(buildSite({ catalog, volume }).code, 0);
    assert.ok(!isRed(averageColor(volume, coverOf(volume, 'mix'))));
  });
});
