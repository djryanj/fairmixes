// The server half of listen tracking: the player reports what it is doing to a path on the same
// site, nginx answers 204 and writes one JSON line per valid event to its own log. There is no
// backend and no state; counting is done on the log.
import { before, after, describe, it } from 'node:test';
import assert from 'node:assert/strict';
import { makeCatalog, removeDir, tone } from '../lib/fixtures.mjs';
import { buildSite, createOutVolume, removeVolume, startWeb, waitForWeb } from '../lib/site.mjs';

describe('the listen beacon endpoint', () => {
  let catalog, volume, web;

  before(async () => {
    catalog = makeCatalog();
    volume = createOutVolume();
    tone(catalog, 'Alpha Mix.mp3');
    assert.equal(buildSite({ catalog, volume }).code, 0);
    web = startWeb(volume);
    await waitForWeb(web.url);
  });

  after(() => {
    web?.stop();
    removeDir(catalog);
    removeVolume(volume);
  });

  const beacon = (query, options = {}) => fetch(`${web.url}/_l?${query}`, { method: 'POST', ...options });
  const jsonLines = () => web.logs().split('\n').filter(line => line.startsWith('{"time"')).map(line => JSON.parse(line));

  it('answers a valid event with 204 and logs one JSON line with its fields', async () => {
    const response = await beacon('e=beat&s=abc123&t=0&p=95&d=3600&u=/alpha-mix/', {
      headers: { 'User-Agent': 'TestPhone/1.0' }
    });
    assert.equal(response.status, 204);
    const line = jsonLines().find(l => l.session === 'abc123');
    assert.ok(line, web.logs());
    assert.equal(line.event, 'beat');
    assert.equal(line.track, '0');
    assert.equal(line.position, '95');
    assert.equal(line.duration, '3600');
    assert.equal(line.page, '/alpha-mix/');
    assert.equal(line.user_agent, 'TestPhone/1.0');
    assert.match(line.time, /^\d{4}-\d\d-\d\dT/);
  });

  it('logs how old an event is when the player held it back while offline', async () => {
    await beacon('e=beat&s=late1&a=3600');
    await beacon('e=beat&s=late2');
    assert.equal(jsonLines().find(l => l.session === 'late1').age, '3600');
    assert.equal(jsonLines().find(l => l.session === 'late2').age, '');
  });

  it('logs why a play failed, and with what state the browser was in', async () => {
    assert.equal((await beacon('e=fail&s=f1&r=play-rejected:NotAllowedError&x=rs0.ns1.sw1.sk1.ec0')).status, 204);
    const line = jsonLines().find(l => l.session === 'f1');
    assert.ok(line, web.logs());
    assert.equal(line.event, 'fail');
    assert.equal(line.reason, 'play-rejected:NotAllowedError');
    assert.equal(line.detail, 'rs0.ns1.sw1.sk1.ec0');
  });

  it('logs what the player noted (info) and how often a beat waited for data', async () => {
    assert.equal((await beacon('e=info&s=i1&r=interrupted:hidden')).status, 204);
    assert.equal((await beacon('e=beat&s=i2&w=3&wm=1200')).status, 204);
    const info = jsonLines().find(l => l.session === 'i1');
    assert.ok(info, web.logs());
    assert.equal(info.event, 'info');
    const beat = jsonLines().find(l => l.session === 'i2');
    assert.equal(beat.waits, '3');
    assert.equal(beat.wait_ms, '1200');
  });

  it('accepts play, beat, stop and fail, and nothing else', async () => {
    for (const event of ['play', 'beat', 'stop']) assert.equal((await beacon(`e=${event}&s=ok-${event}`)).status, 204);
    assert.equal((await beacon('e=hack&s=bad-event')).status, 204);
    const sessions = jsonLines().map(l => l.session);
    for (const event of ['play', 'beat', 'stop']) assert.ok(sessions.includes(`ok-${event}`), event);
    assert.ok(!sessions.includes('bad-event'));
  });

  it('cannot be made to forge log lines', async () => {
    await beacon('e=play&s=%22%2C%22event%22%3A%22stop%22%2C%22x%22%3A%22&t=%0A%7B%22session%22%3A%22forged%22%7D');
    assert.ok(!jsonLines().some(l => l.session === 'forged'));
    assert.ok(jsonLines().every(l => ['play', 'beat', 'stop', 'fail', 'info'].includes(l.event)));
  });

  it('ignores other methods', async () => {
    assert.equal((await fetch(`${web.url}/_l?e=play&s=viaget`)).status, 405);
    assert.ok(!jsonLines().some(l => l.session === 'viaget'));
  });

  it('keeps beacon requests out of the ordinary access log', async () => {
    await beacon('e=play&s=quiet-one');
    const ordinary = web.logs().split('\n').filter(line => line.includes('/_l') && !line.startsWith('{'));
    assert.deepEqual(ordinary, []);
  });

  it('sends the security headers like everything else', async () => {
    const response = await beacon('e=play&s=headers');
    assert.equal(response.headers.get('x-content-type-options'), 'nosniff');
    assert.equal(response.headers.get('server'), 'nginx');
  });

  it('answers a flood from one client with 503 rather than filling the log', async () => {
    const results = await Promise.all(Array.from({ length: 80 }, (_, i) =>
      beacon(`e=beat&s=flood-${i}`, { headers: { 'CF-Connecting-IP': '198.51.100.9' } })));
    const statuses = results.map(r => r.status);
    assert.ok(statuses.includes(503), 'no request was limited');
    assert.ok(statuses.filter(s => s === 204).length >= 10, 'a normal burst must still be accepted');
    assert.ok(jsonLines().filter(l => l.session.startsWith('flood-')).length < 80);
  });
});
