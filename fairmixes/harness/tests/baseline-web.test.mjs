// The real fairmixes-web image serving what the real builder wrote, mounted read-only the way
// the cluster mounts it.
import { before, after, describe, it } from 'node:test';
import assert from 'node:assert/strict';
import { makeCatalog, removeDir, tone } from '../lib/fixtures.mjs';
import {
  buildSite, createOutVolume, readBuildFile, removeVolume, startWeb, waitForWeb
} from '../lib/site.mjs';

describe('serving the built site', () => {
  let catalog, volume, web, page;

  before(async () => {
    catalog = makeCatalog();
    volume = createOutVolume();
    tone(catalog, 'Alpha Mix.mp3', { title: 'Alpha' });
    const built = buildSite({ catalog, volume });
    assert.equal(built.code, 0, built.stdout + built.stderr);
    web = startWeb(volume);
    await waitForWeb(web.url);
    page = readBuildFile(volume, 'alpha-mix/index.html');
  });

  after(() => {
    web?.stop();
    removeDir(catalog);
    removeVolume(volume);
  });

  const get = (path, headers) => fetch(web.url + path, { headers, redirect: 'manual' });
  const source = type => page.match(new RegExp(`<source src="([^"]+)" type="${type}"`))[1];

  it('serves the homepage, a mix page and the feed', async () => {
    for (const [path, type] of [
      ['/', 'text/html'], ['/alpha-mix/', 'text/html'], ['/homepage/feed.rss', 'application/rss+xml']
    ]) {
      const response = await get(path);
      assert.equal(response.status, 200, path);
      assert.ok(response.headers.get('content-type').startsWith(type), `${path}: ${response.headers.get('content-type')}`);
    }
  });

  it('serves streams with the right type and answers range requests, which seeking needs', async () => {
    for (const [type, expected] of [['audio\\/ogg; codecs=opus', /^audio\/(ogg|opus)/], ['audio\\/mpeg', /^audio\/mpeg/]]) {
      const url = '/alpha-mix/' + source(type);
      const whole = await get(url);
      assert.equal(whole.status, 200, url);
      assert.match(whole.headers.get('content-type'), expected, url);
      assert.equal(whole.headers.get('accept-ranges'), 'bytes', url);
      assert.equal(whole.headers.get('x-content-type-options'), 'nosniff', url);

      const partial = await get(url, { Range: 'bytes=0-99' });
      assert.equal(partial.status, 206, url);
      assert.match(partial.headers.get('content-range'), /^bytes 0-99\/\d+$/, url);
      assert.equal((await partial.arrayBuffer()).byteLength, 100, url);
    }
  });

  it('sends the security headers', async () => {
    const response = await get('/');
    assert.equal(response.headers.get('x-content-type-options'), 'nosniff');
    assert.equal(response.headers.get('x-frame-options'), 'SAMEORIGIN');
    assert.equal(response.headers.get('referrer-policy'), 'strict-origin-when-cross-origin');
  });

  it('exposes nothing but the built site', async () => {
    for (const path of [
      '/.faircamp_site/', '/.faircamp_site/build/', '/stage/', '/cache/', '/../stage/', '/.hidden',
      '/alpha-mix/opus-96/'
    ]) {
      const response = await get(path);
      assert.ok([403, 404].includes(response.status), `${path} answered ${response.status}`);
    }
  });
});
