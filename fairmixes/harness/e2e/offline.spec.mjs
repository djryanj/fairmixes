// Offline listening, designed for airplane mode: everything is downloaded while online, then the
// network is switched off for the whole browser (context.setOffline), never by stopping the
// server. "Closed and reopened" is a persistent browser profile, so the service worker and the
// stored audio must really survive a restart.
import { test, expect, chromium } from '@playwright/test';
import { mkdtempSync, rmSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';

const site = () => process.env.FAIRMIXES_URL;
const MIB = 1024 * 1024;

test.describe.configure({ mode: 'serial' });
test.setTimeout(120_000);

let profile;
const open = async () => {
  const context = await chromium.launchPersistentContext(profile, { baseURL: site() });
  const page = context.pages()[0] ?? await context.newPage();
  return { context, page };
};

test.beforeEach(() => { profile = mkdtempSync(join(tmpdir(), 'fairmixes-profile-')); });
test.afterEach(() => {
  try { rmSync(profile, { recursive: true, force: true, maxRetries: 10, retryDelay: 300 }); } catch {}
});

const offline = page => page.locator('.offline');
const state = page => offline(page).getAttribute('data-state');
const position = page => page.evaluate(() => document.querySelector('audio').currentTime);

async function visit(page, path) {
  await page.goto(`${site()}${path}`);
  await page.evaluate(() => navigator.serviceWorker.ready);
}

async function download(page, path = '/long-mix/') {
  await visit(page, path);
  await page.locator('button.offline_download').click();
  await expect(offline(page)).toHaveAttribute('data-state', 'ready', { timeout: 60_000 });
}

test('registers a service worker and offers a download on a mix page', async () => {
  const { context, page } = await open();
  await visit(page, '/long-mix/');
  expect(await page.evaluate(() => navigator.serviceWorker.controller !== null || navigator.serviceWorker.ready.then(() => true))).toBeTruthy();
  await expect(offline(page)).toHaveAttribute('data-state', 'idle');
  await expect(page.locator('button.offline_download')).toBeVisible();
  await context.close();
});

test('has a web app manifest the site can be installed from', async () => {
  const { context, page } = await open();
  await visit(page, '/');
  const href = await page.locator('link[rel=manifest]').getAttribute('href');
  const response = await page.request.get(new URL(href, page.url()).href);
  expect(response.ok()).toBe(true);
  const manifest = await response.json();
  expect(manifest.name).toBeTruthy();
  expect(manifest.display).toBe('standalone');
  expect(manifest.start_url).toBeTruthy();
  expect(manifest.icons.length).toBeGreaterThan(0);
  await context.close();
});

test('a downloaded mix opens, plays and seeks with no network, after the browser was closed and reopened', async () => {
  let { context, page } = await open();
  await visit(page, '/');
  await download(page);
  await context.close();

  ({ context, page } = await open());
  await context.setOffline(true);

  await page.goto(`${site()}/`);
  await expect(page.locator('main')).toContainText('Long');
  await page.goto(`${site()}/long-mix/`);
  await expect(offline(page)).toHaveAttribute('data-state', 'ready');
  await page.locator('button.emphasized.listen').click();
  await expect.poll(() => position(page), { timeout: 30_000 }).toBeGreaterThan(3);

  await page.evaluate(() => { document.querySelector('audio').currentTime = 600; });
  await expect.poll(() => position(page), { timeout: 30_000 }).toBeGreaterThan(602);
  expect(await page.evaluate(() => document.querySelector('audio').error)).toBeNull();

  const at = Math.floor(await position(page));
  await page.reload();
  await expect(page.locator('button.emphasized.listen .label')).toHaveText('Resume');
  await page.locator('button.emphasized.listen').click();
  await expect.poll(() => position(page), { timeout: 30_000 }).toBeGreaterThan(at - 2);
  await context.close();
});

test('losing the network in the middle of playback neither stops nor errors a downloaded mix', async () => {
  const { context, page } = await open();
  const failed = [];
  page.on('requestfailed', request => failed.push(`${request.url()} ${request.failure()?.errorText}`));
  await visit(page, '/');
  await download(page);
  await page.locator('button.emphasized.listen').click();
  await expect.poll(() => position(page), { timeout: 30_000 }).toBeGreaterThan(3);

  await context.setOffline(true);
  const at = await position(page);
  await expect.poll(() => position(page), { timeout: 15_000 }).toBeGreaterThan(at + 4);
  expect(await page.evaluate(() => document.querySelector('audio').error)).toBeNull();
  await expect(page.locator('button.emphasized.listen .label')).not.toHaveText('Reconnecting…');
  // A browser cancelling a read it no longer needs (ERR_ABORTED) is not a request that reached for the network.
  expect(failed.filter(line => /\.(opus|mp3) /.test(line) && !line.endsWith('ERR_ABORTED'))).toEqual([]);
  await context.close();
});

test('listens made offline are reported with their age once the network is back, and cost playback nothing', async () => {
  const { context, page } = await open();
  await visit(page, '/');
  await download(page);
  await context.setOffline(true);

  const sent = [];
  page.on('request', request => {
    const url = new URL(request.url());
    if (url.pathname === '/_l') sent.push(url.searchParams);
  });

  await page.locator('button.emphasized.listen').click();
  await expect.poll(() => position(page), { timeout: 30_000 }).toBeGreaterThan(5);
  await page.evaluate(() => document.querySelector('audio').pause());
  expect(sent).toHaveLength(0);

  await context.setOffline(false);
  await expect.poll(() => sent.map(params => params.get('e')), { timeout: 15_000 }).toEqual(expect.arrayContaining(['play', 'stop']));
  for (const params of sent) expect(Number(params.get('a'))).toBeGreaterThanOrEqual(0);
  expect(Math.max(...sent.map(params => Number(params.get('a'))))).toBeGreaterThanOrEqual(4);
  await context.close();
});

test('a mix that was not downloaded says so, and its listen button does not pretend to work', async () => {
  let { context, page } = await open();
  await visit(page, '/');
  await visit(page, '/alpha-mix/');
  await context.close();

  ({ context, page } = await open());
  await context.setOffline(true);
  await page.goto(`${site()}/alpha-mix/`);
  await expect(offline(page)).toHaveAttribute('data-state', 'unavailable');
  await expect(offline(page)).toContainText('not available offline');
  await expect(page.locator('button.emphasized.listen')).toBeDisabled();
  await context.close();
});

test('a page that was never opened offline gets a plain explanation, not a browser error page', async () => {
  let { context, page } = await open();
  await visit(page, '/');
  await context.close();

  ({ context, page } = await open());
  await context.setOffline(true);
  await page.goto(`${site()}/beta-mix/`);
  await expect(page.locator('body')).toContainText('offline');
  await context.close();
});

test('a download cut off by losing the network keeps its progress and finishes when the network is back', async () => {
  const { context, page } = await open();
  await visit(page, '/long-mix/');

  const starts = [];
  let cut = false;
  await page.route('**/*.opus', async route => {
    const range = route.request().headers().range ?? '';
    const start = Number(/bytes=(\d+)-/.exec(range)?.[1] ?? 0);
    if (route.request().method() === 'GET') starts.push(start);
    if (!cut && start >= 3 * MIB) {
      cut = true;
      await context.setOffline(true);
      return route.abort('internetdisconnected');
    }
    return route.continue();
  });

  await page.locator('button.offline_download').click();
  await expect(offline(page)).toHaveAttribute('data-state', 'paused', { timeout: 30_000 });
  const partial = Number(await offline(page).getAttribute('data-bytes'));
  expect(partial).toBeGreaterThanOrEqual(3 * MIB);

  const before = starts.length;
  await context.setOffline(false);
  await expect(offline(page)).toHaveAttribute('data-state', 'ready', { timeout: 60_000 });
  expect(Math.min(...starts.slice(before))).toBeGreaterThanOrEqual(partial);
  await context.close();
});

test('a download that was cut off is still there after the browser is reopened and can be finished', async () => {
  let { context, page } = await open();
  await visit(page, '/long-mix/');
  let cut = false;
  await page.route('**/*.opus', async route => {
    const start = Number(/bytes=(\d+)-/.exec(route.request().headers().range ?? '')?.[1] ?? 0);
    if (!cut && start >= 3 * MIB) {
      cut = true;
      await context.setOffline(true);
      return route.abort('internetdisconnected');
    }
    return route.continue();
  });
  await page.locator('button.offline_download').click();
  await expect(offline(page)).toHaveAttribute('data-state', 'paused', { timeout: 30_000 });
  await context.close();

  ({ context, page } = await open());
  await visit(page, '/long-mix/');
  await expect(offline(page)).toHaveAttribute('data-state', 'paused');
  await page.locator('button.offline_download').click();
  await expect(offline(page)).toHaveAttribute('data-state', 'ready', { timeout: 60_000 });
  await context.close();
});

test('a mix replaced on the server is flagged as out of date, and the old copy keeps working until updated', async () => {
  const { context, page } = await open();
  await visit(page, '/');
  await download(page);

  await page.route('**/*.opus', route => route.request().method() === 'HEAD'
    ? route.fulfill({ status: 200, headers: { etag: '"replaced"', 'content-length': '1' } })
    : route.continue());
  await page.reload();
  await expect(offline(page)).toHaveAttribute('data-state', 'stale', { timeout: 30_000 });

  await page.unroute('**/*.opus');
  await context.setOffline(true);
  await page.locator('button.emphasized.listen').click();
  await expect.poll(() => position(page), { timeout: 30_000 }).toBeGreaterThan(3);
  await context.close();
});

test('storage the browser cleared is noticed, not played from silently', async () => {
  const { context, page } = await open();
  await visit(page, '/');
  await download(page);

  // Only the audio goes: a browser that clears everything also forgets the service worker and the pages
  // (the previous test covers what a visitor sees then).
  await page.evaluate(() => caches.delete("fairmixes-offline-v1"));
  await context.setOffline(true);
  await page.reload();
  await expect(offline(page)).toHaveAttribute('data-state', 'cleared');
  await expect(page.locator('button.emphasized.listen')).toBeDisabled();
  await context.close();
});

test('a downloaded mix can be removed, and the downloads list on the home page shows it with its size', async () => {
  const { context, page } = await open();
  await visit(page, '/');
  await download(page);

  await visit(page, '/');
  const list = page.locator('.offline_list');
  await expect(list).toContainText('Long');
  await expect(list).toContainText(/MB/);
  // On a phone it must sit inside the page margins like everything else, not against the screen edge.
  await page.setViewportSize({ width: 390, height: 800 });
  const box = await list.boundingBox();
  expect(box.x).toBeGreaterThanOrEqual(12);
  expect(box.x + box.width).toBeLessThanOrEqual(390 - 12);
  expect(await list.locator('h2').evaluate(h => parseFloat(getComputedStyle(h).fontSize))).toBeLessThan(26);
  await list.locator('button.offline_remove').click();
  await expect(list).toBeHidden();

  await page.goto(`${site()}/long-mix/`);
  await expect(offline(page)).toHaveAttribute('data-state', 'idle');
  await context.close();
});

test('pages need nothing from outside the site, so they load as they are with no network', async () => {
  const { context, page } = await open();
  const origins = new Set();
  page.on('request', request => origins.add(new URL(request.url()).origin));
  await visit(page, '/');
  await visit(page, '/long-mix/');
  expect([...origins]).toEqual([new URL(site()).origin]);
  await context.close();
});

// iOS Safari is fussy about media that goes through a service worker, so audio that was not
// downloaded must reach the browser without the worker touching it.
const audioFromWorker = page => {
  const seen = [];
  page.on('response', response => {
    if (/\.(opus|mp3|m4a)$/.test(new URL(response.url()).pathname) && response.request().method() === 'GET') seen.push(response.fromServiceWorker());
  });
  return seen;
};

test('audio that was not downloaded does not go through the service worker, audio that was, does', async () => {
  const { context, page } = await open();
  const seen = audioFromWorker(page);

  await visit(page, '/long-mix/');
  await page.reload();
  await page.evaluate(() => navigator.serviceWorker.ready);
  await page.waitForTimeout(1_000);
  await page.locator('button.emphasized.listen').click();
  await expect.poll(() => position(page), { timeout: 30_000 }).toBeGreaterThan(2);
  expect(seen.length).toBeGreaterThan(0);
  expect(seen.every(fromWorker => fromWorker === false), `fromServiceWorker: ${seen}`).toBe(true);

  await page.locator('button.emphasized.listen').click();
  await download(page);
  seen.length = 0;
  await page.reload();
  await page.evaluate(() => navigator.serviceWorker.ready);
  await page.waitForTimeout(1_000);
  await page.locator('button.emphasized.listen').click();
  await expect.poll(() => position(page), { timeout: 30_000 }).toBeGreaterThan(2);
  expect(seen.length).toBeGreaterThan(0);
  expect(seen.every(fromWorker => fromWorker === true), `fromServiceWorker: ${seen}`).toBe(true);
  await context.close();
});

test('a mix downloaded a moment ago is played from the download, not the network, without reloading the page', async () => {
  const { context, page } = await open();
  await visit(page, '/');
  await download(page);
  const seen = audioFromWorker(page);
  await page.locator('button.emphasized.listen').click();
  await expect.poll(() => position(page), { timeout: 30_000 }).toBeGreaterThan(2);
  expect(seen.length).toBeGreaterThan(0);
  expect(seen.every(fromWorker => fromWorker === true), `fromServiceWorker: ${seen}`).toBe(true);
  await context.close();
});
