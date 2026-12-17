// What the web image does about scanners and about being cached, with the real images.
import { before, after, describe, it } from 'node:test';
import assert from 'node:assert/strict';
import { makeCatalog, removeDir, tone } from '../lib/fixtures.mjs';
import {
  buildSite, createOutVolume, readBuildFile, removeVolume, startWeb, waitForWeb
} from '../lib/site.mjs';

const audioUrls = html => [...html.matchAll(/<source src="([^"]+)"/g)].map(m => m[1]);

describe('the web image under probing', () => {
  let catalog, volume, web, page;

  before(async () => {
    catalog = makeCatalog();
    volume = createOutVolume();
    tone(catalog, 'Alpha Mix.mp3', { title: 'Alpha' });
    assert.equal(buildSite({ catalog, volume }).code, 0);
    web = startWeb(volume);
    await waitForWeb(web.url);
    page = readBuildFile(volume, 'alpha-mix/index.html');
  });

  after(() => {
    web?.stop();
    removeDir(catalog);
    removeVolume(volume);
  });

  const get = (path, options = {}) => fetch(web.url + path, { redirect: 'manual', ...options });

  it('does not announce its version', async () => {
    const response = await get('/');
    assert.equal(response.headers.get('server'), 'nginx');
  });

  it('answers the usual scanner paths with 404 and refuses other methods', async () => {
    for (const path of ['/wp-login.php', '/wp-admin/', '/.env', '/.git/config', '/xmlrpc.php', '/phpinfo.php']) {
      assert.equal((await get(path)).status, 404, path);
    }
    for (const method of ['POST', 'PUT', 'DELETE']) {
      const status = (await get('/', { method, body: 'x' })).status;
      assert.ok([403, 405].includes(status), `${method} answered ${status}`);
    }
  });

  it('logs the client address Cloudflare reports, because every hop in the cluster hides it', async () => {
    await get('/', { headers: { 'CF-Connecting-IP': '203.0.113.7' } });
    assert.match(web.logs(), /"GET \/ HTTP\/1\.1" 200 .*203\.0\.113\.7/);
  });

  it('makes browsers revalidate audio, so a replaced mix is never served stale', async () => {
    const urls = audioUrls(page);
    assert.ok(urls.length >= 2);
    for (const url of urls) {
      const response = await get('/alpha-mix/' + url, { method: 'HEAD' });
      assert.equal(response.headers.get('cache-control'), 'no-cache', url);
      assert.ok(response.headers.get('etag'), url);
    }
  });

  it('makes browsers revalidate the service worker, so a fix reaches every listener', async () => {
    const response = await get('/sw.js');
    assert.equal(response.status, 200);
    assert.equal(response.headers.get('cache-control'), 'no-cache');
    assert.match(response.headers.get('content-type'), /javascript/);
    assert.equal(response.headers.get('x-content-type-options'), 'nosniff');
  });

  it('serves the web app manifest as a manifest', async () => {
    const response = await get('/manifest.webmanifest');
    assert.equal(response.status, 200);
    assert.match(response.headers.get('content-type'), /manifest\+json|application\/json/);
  });
});

// Why audio must revalidate rather than be cached "immutable": Faircamp's directory hash in the
// address does not come from the audio, so a replaced mix is published under the same address.
describe('a replaced mix', () => {
  it('keeps its audio addresses', () => {
    const catalog = makeCatalog();
    const volume = createOutVolume();
    try {
      tone(catalog, 'Mix.mp3', { seconds: 5 });
      assert.equal(buildSite({ catalog, volume }).code, 0);
      const before = audioUrls(readBuildFile(volume, 'mix/index.html'));
      tone(catalog, 'Mix.mp3', { seconds: 7 });
      assert.equal(buildSite({ catalog, volume }).code, 0);
      const after = audioUrls(readBuildFile(volume, 'mix/index.html'));
      assert.deepEqual(after, before);
    } finally {
      removeDir(catalog);
      removeVolume(volume);
    }
  });
});
