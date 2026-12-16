// What stock Faircamp 2.0.2 gets wrong for us. Each test here pins today's behaviour so an
// upstream merge that changes it is noticed. When a feature fixes a gap, its first step is to
// replace the matching test with one asserting the desired behaviour (red), then delete this one.
import { before, after, describe, it } from 'node:test';
import assert from 'node:assert/strict';
import { makeCatalog, removeDir, tone } from '../lib/fixtures.mjs';
import { buildSite, createOutVolume, listBuild, removeVolume } from '../lib/site.mjs';

describe('known gap: AAC input', () => {
  let catalog, volume, result;

  before(() => {
    catalog = makeCatalog();
    volume = createOutVolume();
    tone(catalog, 'Aac Mix.m4a');
    result = buildSite({ catalog, volume });
  });

  after(() => {
    removeDir(catalog);
    removeVolume(volume);
  });

  it('is silently published as a release with no tracks', () => {
    assert.equal(result.code, 0);
    assert.match(result.stdout, /0 tracks/);
    const files = listBuild(volume);
    assert.ok(files.includes('./aac-mix/index.html'));
    assert.ok(!files.some(f => /\.(m4a|aac|opus|mp3)$/.test(f)));
  });
});
