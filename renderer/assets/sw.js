// SPDX-FileCopyrightText: 2026 fairmixes contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

// The service worker behind offline listening. Two caches:
//   SHELL: pages, styles, scripts and images, kept as they were last seen online (network first, so
//          an online visitor always gets the current site).
//   STORE: audio that a visitor chose to download, in 1 MiB pieces plus one small record per file
//          (written by offline.js, read here). Answered with proper range responses, so seeking works.
// Audio is never taken from SHELL and nothing in SHELL is ever audio.

const SHELL = 'fairmixes-shell-v1';
const STORE = 'fairmixes-offline-v1';
const NAVIGATION_PATIENCE_MS = 4000;
const SERVED_AT_ONCE_BYTES = 8 * 1024 * 1024;
const AUDIO_PATH = /\.(mp3|opus|m4a|aac|ogg|oga|flac|wav|aif|aiff)$/i;
const CACHEABLE_TYPE = /^(text\/(html|css|javascript)|application\/(javascript|json|manifest\+json)|image\/|font\/)/;

const keyFor = (kind, url, n = '') => new URL(`__offline__/${kind}${n === '' ? '' : `/${n}`}?u=${encodeURIComponent(url)}`, self.registration.scope).href;

// The audio the worker has anything of (a finished or half-finished download). Everything else is
// left to the browser, because iOS Safari does not play audio reliably when a worker answers for
// it. The worker is stopped and started all the time, so this is read again on every start, every
// page load and whenever offline.js says a download was made or removed. Until it has been read,
// the worker answers every audio request itself, which is right for saved audio and merely
// redundant for the rest.
let savedAudio = null;

function readSavedAudio() {
    return caches.open(STORE)
        .then(store => store.keys())
        .then(requests => {
            const urls = new Set();
            for (const request of requests) {
                const url = new URL(request.url);
                if (url.pathname.endsWith('/__offline__/meta')) urls.add(url.searchParams.get('u'));
            }
            savedAudio = urls;
        })
        .catch(() => { savedAudio = null; });
}

readSavedAudio();

self.addEventListener('message', event => {
    if (event.data === 'saved-changed') event.waitUntil(readSavedAudio());
});

self.addEventListener('install', event => {
    // The listen beacon is sent while a page is being left, and a worker that has to be woken for it
    // can lose it. Where the browser lets us (static routing), it does not see it at all.
    if (event.addRoutes) {
        event.addRoutes([{ condition: { urlPattern: new URLPattern({ pathname: '/_l' }) }, source: 'network' }]).catch(() => {});
    }

    self.skipWaiting();
});

self.addEventListener('activate', event => {
    event.waitUntil((async () => {
        for (const name of await caches.keys()) {
            if (name.startsWith('fairmixes-shell-') && name !== SHELL) await caches.delete(name);
        }
        await self.clients.claim();
    })());
});

self.addEventListener('fetch', event => {
    const request = event.request;
    if (request.method !== 'GET' || request.headers.has('x-fairmixes-bypass')) return;

    const url = new URL(request.url);
    if (url.origin !== self.location.origin) return;

    if (AUDIO_PATH.test(url.pathname) || request.destination === 'audio' || request.destination === 'video') {
        if (savedAudio && !savedAudio.has(request.url)) return;
        event.respondWith(audio(request));
    } else {
        if (request.mode === 'navigate') event.waitUntil(readSavedAudio());
        event.respondWith(site(request));
    }
});

async function audio(request) {
    const store = await caches.open(STORE);
    const record = await store.match(keyFor('meta', request.url)).then(response => response?.json());

    if (record?.complete) {
        const served = await fromStore(store, record, request.headers.get('range'));
        if (served) return served;
    }

    return fetch(request);
}

async function fromStore(store, record, rangeHeader) {
    const { size, piece, type, etag } = record;
    const headers = { 'Accept-Ranges': 'bytes', 'Content-Type': type };
    if (etag) headers.ETag = etag;

    let start = 0;
    let end = size - 1;
    let status = 200;

    if (rangeHeader) {
        const match = /^bytes=(\d*)-(\d*)$/.exec(rangeHeader);
        if (!match || (match[1] === '' && match[2] === '')) return null;

        if (match[1] === '') {
            start = Math.max(0, size - Number(match[2]));
        } else {
            start = Number(match[1]);
            if (match[2] !== '') end = Math.min(Number(match[2]), size - 1);
        }

        if (start >= size || start > end) {
            return new Response(null, { status: 416, headers: { 'Content-Range': `bytes */${size}` } });
        }

        end = Math.min(end, start + SERVED_AT_ONCE_BYTES - 1);
        status = 206;
        headers['Content-Range'] = `bytes ${start}-${end}/${size}`;
    }

    const first = Math.floor(start / piece);
    const last = Math.floor(end / piece);
    const blobs = [];

    for (let n = first; n <= last; n++) {
        const stored = await store.match(keyFor('piece', record.url, n));
        if (!stored) return null;
        blobs.push(await stored.blob());
    }

    const body = new Blob(blobs).slice(start - first * piece, end - first * piece + 1);
    headers['Content-Length'] = String(end - start + 1);

    return new Response(body, { status, headers });
}

async function site(request) {
    const cache = await caches.open(SHELL);

    const network = fetch(request).then(response => {
        if (cacheable(response)) cache.put(request, response.clone());
        return response;
    });

    network.catch(() => {});

    const impatient = new Promise(resolve => setTimeout(resolve, NAVIGATION_PATIENCE_MS))
        .then(() => cache.match(request))
        .then(cached => cached ?? new Promise(() => {}));

    try {
        return await Promise.race([network, impatient]);
    } catch {
        const cached = await cache.match(request);
        if (cached) return cached;
        if (request.mode === 'navigate') return unavailablePage();
        return Response.error();
    }
}

function cacheable(response) {
    return response.status === 200
        && response.type === 'basic'
        && !response.redirected
        && CACHEABLE_TYPE.test(response.headers.get('content-type') ?? '');
}

function unavailablePage() {
    const html = `<!DOCTYPE html><html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width, initial-scale=1"><title>Offline</title></head><body style="font-family:sans-serif;max-width:32rem;margin:3rem auto;padding:0 1rem"><h1>You are offline</h1><p>This page has not been saved for offline use. Mixes you downloaded while online are still available from the home page.</p></body></html>`;
    return new Response(html, { status: 503, headers: { 'Content-Type': 'text/html; charset=utf-8' } });
}
