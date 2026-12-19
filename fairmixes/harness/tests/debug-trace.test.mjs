// TEMPORARY debug build (see CHANGELOG): what the web server logs so one failing play can be
// followed from the client through Cloudflare, Traefik and Linkerd to nginx.
import { before, after, describe, it } from 'node:test';
import assert from 'node:assert/strict';
import { makeCatalog, removeDir, tone } from '../lib/fixtures.mjs';
import { buildSite, createOutVolume, removeVolume, startWeb, waitForWeb } from '../lib/site.mjs';

describe('the debug trace log', () => {
  let catalog, volume, web, audio;

  before(async () => {
    catalog = makeCatalog();
    volume = createOutVolume();
    tone(catalog, 'Alpha Mix.mp3', { title: 'Alpha' });
    assert.equal(buildSite({ catalog, volume }).code, 0);
    web = startWeb(volume);
    await waitForWeb(web.url);
    const page = await (await fetch(`${web.url}/alpha-mix/`)).text();
    audio = [...page.matchAll(/<source src="([^"]+)"/g)].map(m => m[1])[0];
  });

  after(() => {
    web?.stop();
    removeDir(catalog);
    removeVolume(volume);
  });

  const dbg = () => web.logs().split('\n').filter(line => line.startsWith('{"dbg"')).map(line => JSON.parse(line));

  it('answers the path probe with 204 and logs it with the trace headers and how long it took', async () => {
    const traceparent = '00-0af7651916cd43dd8448eb211c80319c-b7ad6b7169203331-01';
    const response = await fetch(`${web.url}/_t?s=probe1&n=1`, { headers: { traceparent, 'CF-Ray': '8abc123def-YYC', 'CF-Connecting-IP': '203.0.113.9' } });
    assert.equal(response.status, 204);
    const line = dbg().find(l => l.uri === '/_t' && l.args.includes('s=probe1'));
    assert.ok(line, web.logs());
    assert.equal(line.traceparent, traceparent);
    assert.equal(line.cf_ray, '8abc123def-YYC');
    assert.equal(line.client, '203.0.113.9');
    assert.equal(line.status, '204');
    assert.ok(Number(line.request_time) >= 0);
  });

  it('logs an audio request with its range, status, bytes and duration', async () => {
    const response = await fetch(`${web.url}/alpha-mix/${audio}`, { headers: { Range: 'bytes=0-1', 'CF-Ray': 'ray-audio' } });
    assert.equal(response.status, 206);
    await response.arrayBuffer();
    const line = dbg().find(l => l.cf_ray === 'ray-audio');
    assert.ok(line, web.logs());
    assert.equal(line.status, '206');
    assert.equal(line.range, 'bytes=0-1');
    assert.ok(Number(line.bytes_sent) > 0);
    assert.ok(Number(line.request_time) >= 0);
    assert.ok(line.connection);
  });

  it('does not log ordinary page requests this way', async () => {
    await fetch(`${web.url}/alpha-mix/`, { headers: { 'CF-Ray': 'ray-page' } });
    assert.ok(!dbg().some(l => l.cf_ray === 'ray-page'));
  });

  it('keeps the client trace id and timeline of a failed play in the listen log line', async () => {
    const response = await fetch(`${web.url}/_l?e=fail&s=tl1&r=gave-up&x=rs1.ns2.sw0.sk0.ec0&tid=0af7651916cd43dd8448eb211c80319c&tl=10:tap.0-0,230:loadstart.0-2`, { method: 'POST' });
    assert.equal(response.status, 204);
    const line = web.logs().split('\n').filter(l => l.startsWith('{"time"')).map(l => JSON.parse(l)).find(l => l.session === 'tl1');
    assert.ok(line, web.logs());
    assert.equal(line.tid, '0af7651916cd43dd8448eb211c80319c');
    assert.equal(line.timeline, '10:tap.0-0,230:loadstart.0-2');
  });
});
