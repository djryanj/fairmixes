// SPDX-FileCopyrightText: 2026 fairmixes contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

// Offline listening: a per-page "download" that keeps a mix's audio in the browser's own storage
// (see sw.js for how it is served). Needs a service worker, so it does nothing in a browser without one.

const OFFLINE_PIECE = 1024 * 1024;
const OFFLINE_STORE = 'fairmixes-offline-v1';
const OFFLINE_REGISTRY = 'fairmixesOffline';
const OFFLINE_RETRY_MS = [1000, 2000, 4000];
const OFFLINE_AUDIO = /\.(mp3|opus|m4a|aac|ogg|oga|flac|wav|aif|aiff)$/i;

const offlineScript = document.currentScript;
const offlineRoot = new URL('./', offlineScript.src);

const offlineKey = (kind, url, n = '') => new URL(`__offline__/${kind}${n === '' ? '' : `/${n}`}?u=${encodeURIComponent(url)}`, offlineRoot).href;

function offlineRegistry() {
    try {
        return JSON.parse(localStorage.getItem(OFFLINE_REGISTRY)) ?? {};
    } catch {
        return {};
    }
}

function offlineSaveRegistry(registry) {
    try {
        localStorage.setItem(OFFLINE_REGISTRY, JSON.stringify(registry));
    } catch {}
}

// One address per page, whether it was opened as /mix/ or /mix/index.html.
const offlinePageKey = href => {
    const url = new URL(href, location.href);
    return url.origin + url.pathname.replace(/index\.html$/, '');
};

const offlineMegabytes = bytes => `${(bytes / 1000000).toFixed(bytes < 10000000 ? 1 : 0)} MB`;

async function offlineRecord(store, url) {
    const response = await store.match(offlineKey('meta', url));
    return response ? response.json() : null;
}

async function offlineWriteRecord(store, record) {
    await store.put(offlineKey('meta', record.url), new Response(JSON.stringify(record), { headers: { 'Content-Type': 'application/json' } }));
}

async function offlineForget(store, url) {
    const record = await offlineRecord(store, url);
    const pieces = record ? Math.ceil(record.size / record.piece) : 0;

    for (let n = 0; n < pieces; n++) await store.delete(offlineKey('piece', url, n));

    await store.delete(offlineKey('meta', url));
}

// Whether what the registry promises is really in the store (a browser may clear it at will).
async function offlineIntact(store, urls) {
    for (const url of urls) {
        const record = await offlineRecord(store, url);
        if (!record?.complete) return false;

        const last = Math.ceil(record.size / record.piece) - 1;
        const [first, end] = await Promise.all([
            store.match(offlineKey('piece', url, 0)),
            store.match(offlineKey('piece', url, last))
        ]);
        if (!first || !end) return false;
    }

    return true;
}

// The source the browser itself would play: the first one it can decode.
function offlineAudioUrls() {
    const probe = new Audio();

    return [...document.querySelectorAll('audio')].map(audio => {
        const source = [...audio.querySelectorAll('source')].find(candidate => probe.canPlayType(candidate.type) !== '')
            ?? audio.querySelector('source');
        return source ? new URL(source.getAttribute('src'), location.href).href : null;
    }).filter(Boolean);
}

async function offlineDownload(store, url, onBytes) {
    let record = await offlineRecord(store, url);

    for (let attempt = 0; ;) {
        if (record?.complete) return;

        const start = record?.stored ?? 0;
        const headers = { Range: `bytes=${start}-${start + OFFLINE_PIECE - 1}`, 'x-fairmixes-bypass': '1' };
        if (record) headers['If-Range'] = record.etag;

        let response;
        try {
            response = await fetch(url, { headers, cache: 'no-store' });
            if (response.status !== 206 && response.status !== 200) throw new Error(`status ${response.status}`);
        } catch (error) {
            if (!navigator.onLine || attempt >= OFFLINE_RETRY_MS.length) throw error;
            await new Promise(resolve => setTimeout(resolve, OFFLINE_RETRY_MS[attempt++]));
            continue;
        }
        attempt = 0;

        // A 200 means the whole file (the server ignored the range, or If-Range says it has changed).
        const whole = response.status === 200;
        const blob = await response.blob();
        const etag = response.headers.get('etag') ?? response.headers.get('last-modified') ?? '';
        const size = whole ? blob.size : Number(/\/(\d+)$/.exec(response.headers.get('content-range') ?? '')?.[1]);

        if (!size) throw new Error('unknown size');

        if (whole || !record || record.etag !== etag) {
            if (record) await offlineForget(store, url);
            record = { url, etag, size, piece: OFFLINE_PIECE, stored: 0, complete: false, type: response.headers.get('content-type') ?? 'audio/mpeg' };
            if (!whole && start !== 0) continue;
        }

        const pieces = whole ? Math.ceil(blob.size / OFFLINE_PIECE) : 1;
        for (let n = 0; n < pieces; n++) {
            const piece = whole ? blob.slice(n * OFFLINE_PIECE, (n + 1) * OFFLINE_PIECE) : blob;
            const index = whole ? n : start / OFFLINE_PIECE;
            await store.put(offlineKey('piece', url, index), new Response(piece));
            record.stored = Math.min(size, (index + 1) * OFFLINE_PIECE);
            record.complete = record.stored >= size;
            await offlineWriteRecord(store, record);
            onBytes(piece.size);
        }
    }
}

// The pages and the files they need, fetched through the worker so they land in its cache.
async function offlineSavePages() {
    const seen = new Set();
    const own = offlinePageKey(location.href);
    const pages = [own, own + 'index.html', new URL('./', offlineRoot).href, new URL('index.html', offlineRoot).href];

    for (const entry of performance.getEntriesByType('resource')) {
        const url = new URL(entry.name);
        if (url.origin === location.origin && !OFFLINE_AUDIO.test(url.pathname) && url.pathname !== '/_l') seen.add(url.href);
    }

    for (const page of [new URL('index.html', offlineRoot).href, location.href]) {
        try {
            const html = new DOMParser().parseFromString(await (await fetch(page)).text(), 'text/html');
            const base = new URL(page);
            const addresses = [
                ...html.querySelectorAll('link[href], script[src], img[src], source[src]'),
                ...html.querySelectorAll('[srcset]')
            ].flatMap(element => [
                element.getAttribute('href'),
                element.getAttribute('src'),
                ...(element.getAttribute('srcset') ?? '').split(',').map(candidate => candidate.trim().split(/\s+/)[0])
            ]);

            for (const address of addresses.filter(Boolean)) {
                const url = new URL(address, base);
                if (url.origin === location.origin && !OFFLINE_AUDIO.test(url.pathname)) seen.add(url.href);
            }
        } catch {}
    }

    await Promise.all([...pages, ...seen].map(url => fetch(url).catch(() => {})));
}

async function offlineControlled() {
    const registration = await navigator.serviceWorker.ready;
    if (navigator.serviceWorker.controller) return registration;

    await new Promise(resolve => {
        navigator.serviceWorker.addEventListener('controllerchange', resolve, { once: true });
        setTimeout(resolve, 3000);
    });
    return registration;
}

function offlineBuild(container, listUrls) {
    const T = OFFLINE_JS_T;
    const key = offlinePageKey(location.href);
    const status = document.createElement('span');
    const download = document.createElement('button');
    const remove = document.createElement('button');
    const update = document.createElement('button');
    container.className = 'offline';
    download.className = 'offline_download';
    remove.className = 'offline_remove';
    update.className = 'offline_update';
    remove.textContent = T.remove;
    update.textContent = T.update;
    status.className = 'offline_status';
    for (const button of [download, update, remove]) button.type = 'button';
    // The same look as the other quiet actions of the page (Copy link, Subscribe).
    const actions = document.createElement('div');
    actions.className = 'actions';
    actions.append(download, update, remove);
    container.append(status, actions);

    let progress = null;
    let stale = false;
    let working = false;
    let shownPercent = -1;

    const listenButtons = () => document.querySelectorAll('button.listen');

    const show = (state, text, buttons = {}) => {
        container.dataset.state = state;
        status.textContent = text;
        download.hidden = !buttons.download;
        download.textContent = buttons.download ?? '';
        update.hidden = !buttons.update;
        remove.hidden = !buttons.remove;
        const blocked = !navigator.onLine && (state === 'unavailable' || state === 'cleared');
        for (const button of listenButtons()) button.disabled = blocked;
    };

    async function refresh() {
        const store = await caches.open(OFFLINE_STORE);
        const entry = offlineRegistry()[key];
        container.dataset.bytes = String(progress?.bytes ?? 0);

        if (working) {
            const percent = Math.min(100, Math.floor(100 * progress.bytes / progress.total));
            show('downloading', T.downloading(percent));
            return;
        }

        if (!entry) {
            if (!navigator.onLine) show('unavailable', T.unavailable);
            else show('idle', T.offer, { download: T.download });
            return;
        }

        const intact = await offlineIntact(store, entry.audio);
        if (entry.done && !intact) {
            show('cleared', T.cleared, { download: T.download });
            return;
        }

        if (entry.done) {
            const text = T.ready(offlineMegabytes(entry.size));
            if (stale) show('stale', `${text} ${T.stale}`, { update: true, remove: true });
            else show('ready', text, { remove: true });
            return;
        }

        let stored = 0;
        for (const url of entry.audio) stored += (await offlineRecord(store, url))?.stored ?? 0;
        container.dataset.bytes = String(stored);
        show('paused', T.paused(offlineMegabytes(stored)), { download: T.resume, remove: true });
    }

    async function start(replace) {
        if (working) return;
        const registry = offlineRegistry();
        const store = await caches.open(OFFLINE_STORE);
        const urls = replace ? offlineAudioUrls() : (registry[key]?.audio ?? offlineAudioUrls());

        if (replace) for (const url of urls) await offlineForget(store, url);

        let total = 0;
        for (const url of urls) {
            const head = await fetch(url, { method: 'HEAD', cache: 'no-store' }).catch(() => null);
            total += Number(head?.headers.get('content-length') ?? 0);
        }
        if (!total) total = (registry[key]?.size ?? 1);

        registry[key] = { page: key, title: document.title, audio: urls, size: total, done: false };
        offlineSaveRegistry(registry);
        navigator.storage?.persist?.();

        shownPercent = -1;
        progress = { bytes: 0, total };
        for (const url of urls) progress.bytes += (await offlineRecord(store, url))?.stored ?? 0;
        working = true;
        stale = false;
        await refresh();

        try {
            await offlineControlled();
            await offlineSavePages();
            for (const url of urls) {
                // Only when the shown number changes: the docked player blurs what is behind it, and
                // Firefox on a phone flickers when the page under it changes many times a second.
                await offlineDownload(store, url, bytes => {
                    progress.bytes += bytes;
                    const percent = Math.min(100, Math.floor(100 * progress.bytes / progress.total));
                    if (percent === shownPercent) return;
                    shownPercent = percent;
                    container.dataset.bytes = String(progress.bytes);
                    status.textContent = T.downloading(percent);
                });
            }
            const done = offlineRegistry();
            done[key] = { ...done[key], done: true };
            offlineSaveRegistry(done);
        } catch {
            // stays in the registry as not done: the state is "paused", resumed by the button or when the network returns
        }

        working = false;
        await refresh();
        offlineList();
    }

    download.addEventListener('click', () => start(false));
    update.addEventListener('click', () => start(true));
    remove.addEventListener('click', async () => {
        await offlineRemove(key);
        stale = false;
        await refresh();
    });

    window.addEventListener('online', async () => {
        const entry = offlineRegistry()[key];
        if (entry && !entry.done && !working) start(false);
        else {
            await refresh();
            checkStale();
        }
    });
    window.addEventListener('offline', refresh);

    async function checkStale() {
        const entry = offlineRegistry()[key];
        if (!entry?.done || !navigator.onLine) return;

        const store = await caches.open(OFFLINE_STORE);
        for (const url of entry.audio) {
            const record = await offlineRecord(store, url);
            const head = await fetch(url, { method: 'HEAD', cache: 'no-store' }).catch(() => null);
            if (!record || !head?.ok) continue;

            const etag = head.headers.get('etag') ?? head.headers.get('last-modified') ?? '';
            if (etag !== record.etag || Number(head.headers.get('content-length')) !== record.size) stale = true;
        }

        if (stale) await refresh();
    }

    refresh().then(checkStale);
}

async function offlineRemove(key) {
    const registry = offlineRegistry();
    const store = await caches.open(OFFLINE_STORE);

    for (const url of registry[key]?.audio ?? []) await offlineForget(store, url);

    delete registry[key];
    offlineSaveRegistry(registry);
    offlineList();
}

// On pages without a player: what is stored, with its size, and a way to remove it.
function offlineList() {
    if (document.querySelector('audio')) return;

    const T = OFFLINE_JS_T;
    let list = document.querySelector('.offline_list');
    const entries = Object.values(offlineRegistry()).filter(entry => entry.done);

    if (!entries.length) {
        list?.remove();
        return;
    }

    if (!list) {
        list = document.createElement('section');
        list.className = 'offline_list';
        (document.querySelector('main') ?? document.body).append(list);
    }

    list.replaceChildren();
    const heading = document.createElement('h2');
    heading.textContent = T.listHeading;
    list.append(heading);

    for (const entry of entries) {
        const row = document.createElement('p');
        const link = document.createElement('a');
        link.href = entry.page;
        link.textContent = entry.title;
        const remove = document.createElement('button');
        remove.type = 'button';
        remove.className = 'offline_remove';
        remove.textContent = T.remove;
        remove.addEventListener('click', () => offlineRemove(entry.page));
        row.append(link, ` (${offlineMegabytes(entry.size)}) `, remove);
        list.append(row);
    }
}

if ('serviceWorker' in navigator && 'caches' in window) {
    const style = document.createElement('style');
    style.textContent = `
        .offline { margin-top: 1rem; }
        .offline_status { display: block; }
        .offline .actions { margin-top: .4rem; }
        .offline_list { box-sizing: border-box; margin: 0 var(--page-margin-h, 1rem) 3rem; max-width: calc(100vw - var(--page-margin-h, 1rem) * 2); }
        .offline_list h2 { font-size: 1.3rem; margin: 0 0 .8rem; }
        .offline_list p { align-items: baseline; display: flex; flex-wrap: wrap; gap: .3rem .8rem; margin: .6rem 0; }
    `;
    document.head.append(style);

    navigator.serviceWorker.register(new URL('sw.js', offlineRoot)).catch(() => {});

    if (document.querySelector('audio')) {
        const anchor = document.querySelector('.abstract .actions.primary') ?? document.querySelector('.abstract');
        const container = document.createElement('div');

        if (anchor?.classList.contains('actions')) anchor.after(container);
        else (anchor ?? document.querySelector('main') ?? document.body).append(container);

        offlineBuild(container);
    } else {
        offlineList();
    }
}
