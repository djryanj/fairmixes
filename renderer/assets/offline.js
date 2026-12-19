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

// The service worker leaves audio it has nothing of to the browser, so it has to hear when that changes.
function offlineTellWorker() {
    if (navigator.serviceWorker && navigator.serviceWorker.controller) navigator.serviceWorker.controller.postMessage('saved-changed');
}

async function offlineWriteRecord(store, record) {
    await store.put(offlineKey('meta', record.url), new Response(JSON.stringify(record), { headers: { 'Content-Type': 'application/json' } }));
    offlineTellWorker();
}

async function offlineForget(store, url) {
    const record = await offlineRecord(store, url);
    const pieces = record ? Math.ceil(record.size / record.piece) : 0;

    for (let n = 0; n < pieces; n++) await store.delete(offlineKey('piece', url, n));

    await store.delete(offlineKey('meta', url));
    offlineTellWorker();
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


const OFFLINE_ICON_ATTRIBUTES = 'aria-hidden="true" width="1em" height="1em" viewBox="0 0 64 64" xmlns="http://www.w3.org/2000/svg"';
const OFFLINE_STROKE = 'fill="none" stroke="currentColor" stroke-width="7" stroke-linecap="round" stroke-linejoin="round"';

// The same outline language as the streaming apps use for saving: an arrow while there is nothing
// saved, a ring that fills while saving, a check once it is saved.
function offlineIcon(kind, percent = 0) {
    const circumference = 2 * Math.PI * 24;

    switch (kind) {
        case 'ring':
            return `<svg ${OFFLINE_ICON_ATTRIBUTES}><circle cx="32" cy="32" r="24" fill="none" stroke="currentColor" stroke-opacity=".3" stroke-width="7"/><circle cx="32" cy="32" r="24" fill="none" stroke="currentColor" stroke-width="7" stroke-linecap="round" stroke-dasharray="${(circumference * percent / 100).toFixed(1)} ${circumference.toFixed(1)}" transform="rotate(-90 32 32)"/></svg>`;
        case 'check':
            return `<svg ${OFFLINE_ICON_ATTRIBUTES}><circle cx="32" cy="32" r="26" ${OFFLINE_STROKE}/><path d="M20 33 L29 42 L45 24" ${OFFLINE_STROKE}/></svg>`;
        case 'trash':
            return `<svg ${OFFLINE_ICON_ATTRIBUTES}><path d="M12 18 H52 M25 18 V10 H39 V18 M18 18 L21 54 H43 L46 18 M27 28 V44 M37 28 V44" ${OFFLINE_STROKE}/></svg>`;
        default:
            return `<svg ${OFFLINE_ICON_ATTRIBUTES}><circle cx="32" cy="32" r="26" ${OFFLINE_STROKE}/><path d="M32 18 V43 M21 33 L32 44 L43 33" ${OFFLINE_STROKE}/></svg>`;
    }
}

function offlineButton(className, icon, label) {
    const button = document.createElement('button');
    button.type = 'button';
    button.className = className;
    button.innerHTML = `${icon ? offlineIcon(icon) : ''}<span>${label}</span>`;
    return button;
}

function offlineSetButton(button, icon, label, percent) {
    button.innerHTML = `${offlineIcon(icon, percent)}<span></span>`;
    button.lastChild.textContent = label;
}

function offlineBuild(container, primaryActions) {
    const T = OFFLINE_JS_T;
    const key = offlinePageKey(location.href);
    const status = document.createElement('p');
    status.className = 'offline_status';
    container.className = 'offline';
    container.append(status);

    // Beside Listen and Downloads, in the same style as they have.
    const save = offlineButton('offline_download', 'save', T.save);
    save.title = T.download;
    primaryActions.append(save);

    const sheet = document.createElement('dialog');
    sheet.className = 'offline_sheet';
    const sheetTitle = document.createElement('h2');
    const sheetText = document.createElement('p');
    const sheetActions = document.createElement('div');
    sheetActions.className = 'actions primary';
    const update = offlineButton('offline_update', 'save', T.update);
    const remove = offlineButton('offline_remove', 'trash', T.remove);
    const close = offlineButton('offline_close', null, T.close);
    sheetActions.append(update, remove, close);
    sheet.append(sheetTitle, sheetText, sheetActions);
    container.append(sheet);
    sheetTitle.textContent = document.title;
    close.addEventListener('click', () => sheet.close());
    sheet.addEventListener('click', event => { if (event.target === sheet) sheet.close(); });

    let progress = null;
    let stale = false;
    let working = false;
    let shownPercent = -1;

    const listenButtons = () => document.querySelectorAll('button.listen');

    // pill: how the button beside Listen looks; message: a line under the buttons, only where the
    // state needs explaining; sheet: what the sheet offers once something is saved.
    const show = (state, { pill = null, message = '', sheetMessage = '', canUpdate = false, canRemove = false } = {}) => {
        container.dataset.state = state;
        status.textContent = message;
        status.hidden = !message;
        save.hidden = !pill;
        if (pill) {
            offlineSetButton(save, pill.icon, pill.label, pill.percent);
            save.setAttribute('aria-busy', String(state === 'downloading'));
        }
        sheetText.textContent = sheetMessage;
        update.hidden = !canUpdate;
        remove.hidden = !canRemove;
        const blocked = !navigator.onLine && (state === 'unavailable' || state === 'cleared');
        for (const button of listenButtons()) button.disabled = blocked;
    };

    async function refresh() {
        const store = await caches.open(OFFLINE_STORE);
        const entry = offlineRegistry()[key];
        container.dataset.bytes = String(progress?.bytes ?? 0);

        if (working) {
            const percent = Math.min(100, Math.floor(100 * progress.bytes / progress.total));
            show('downloading', { pill: { icon: 'ring', label: T.downloading(percent), percent } });
            return;
        }

        if (!entry) {
            if (!navigator.onLine) show('unavailable', { message: T.unavailable });
            else show('idle', { pill: { icon: 'save', label: T.save } });
            return;
        }

        const intact = await offlineIntact(store, entry.audio);
        if (entry.done && !intact) {
            show('cleared', { pill: { icon: 'save', label: T.save }, message: T.cleared });
            return;
        }

        if (entry.done) {
            const text = T.ready(offlineMegabytes(entry.size));
            if (stale) show('stale', { pill: { icon: 'check', label: T.updateAvailable }, message: T.stale, sheetMessage: `${text} ${T.stale}`, canUpdate: true, canRemove: true });
            else show('ready', { pill: { icon: 'check', label: T.saved }, sheetMessage: text, canRemove: true });
            return;
        }

        let stored = 0;
        for (const url of entry.audio) stored += (await offlineRecord(store, url))?.stored ?? 0;
        container.dataset.bytes = String(stored);
        const percent = Math.min(100, Math.floor(100 * stored / Math.max(1, entry.size)));
        show('paused', { pill: { icon: 'ring', label: T.resume, percent }, message: T.paused(offlineMegabytes(stored)) });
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
                    offlineSetButton(save, 'ring', T.downloading(percent), percent);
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

    save.addEventListener('click', () => {
        if (container.dataset.state === 'ready' || container.dataset.state === 'stale') sheet.showModal();
        else start(false);
    });
    update.addEventListener('click', () => { sheet.close(); start(true); });
    remove.addEventListener('click', async () => {
        sheet.close();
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
        const row = document.createElement('div');
        row.className = 'offline_row';
        const info = document.createElement('div');
        const link = document.createElement('a');
        link.href = entry.page;
        link.textContent = entry.title;
        const size = document.createElement('span');
        size.textContent = offlineMegabytes(entry.size);
        info.append(link, size);
        const actions = document.createElement('div');
        actions.className = 'actions primary';
        const remove = offlineButton('offline_remove', 'trash', T.remove);
        remove.addEventListener('click', () => offlineRemove(entry.page));
        actions.append(remove);
        row.append(info, actions);
        list.append(row);
    }
}

if ('serviceWorker' in navigator && 'caches' in window) {
    const style = document.createElement('style');
    style.textContent = `
        .offline { margin-top: .6rem; }
        .offline_status { margin: 0; opacity: .8; }
        .offline_sheet { background: var(--b1); border: 0; border-radius: 1rem; box-sizing: border-box; color: var(--f1); max-width: min(26rem, calc(100vw - 2rem)); padding: 1.3rem 1.4rem; width: 100%; }
        .offline_sheet::backdrop { background: rgba(0, 0, 0, .6); }
        .actions.primary button.offline_download, .offline_sheet .actions button, .offline_row .actions button { align-items: center; display: inline-flex; gap: .3em; }
        .actions button.offline_download svg, .offline_sheet .actions svg, .offline_row .actions svg { margin-inline-end: 0; top: .065em; }
        .offline button[hidden], .offline_sheet button[hidden] { display: none; }
        .offline_sheet h2 { font-size: 1.2rem; margin: 0 0 .5rem; }
        .offline_sheet p { margin: 0 0 1.1rem; }
        .offline_sheet .actions { flex-wrap: wrap; }
        .offline_list { box-sizing: border-box; margin: 0 var(--page-margin-h, 1rem) 3rem; max-width: calc(100vw - var(--page-margin-h, 1rem) * 2); }
        .offline_list h2 { font-size: 1.3rem; margin: 0 0 .8rem; }
        .offline_row { align-items: center; border-top: 1px solid rgba(128, 128, 128, .35); display: flex; flex-wrap: wrap; gap: .6rem 1rem; justify-content: space-between; padding: .8rem 0; }
        .offline_row > div:first-child { display: flex; flex-direction: column; min-width: 0; }
        .offline_row > div:first-child span { opacity: .7; }
    `;
    document.head.append(style);

    navigator.serviceWorker.register(new URL('sw.js', offlineRoot)).catch(() => {});

    if (document.querySelector('audio')) {
        const primary = document.querySelector('.abstract .actions.primary');
        const container = document.createElement('div');
        const place = primary ?? document.querySelector('.abstract') ?? document.querySelector('main') ?? document.body;

        if (primary) {
            primary.after(container);
            offlineBuild(container, primary);
        } else {
            const own = document.createElement('div');
            own.className = 'actions primary';
            place.append(own, container);
            offlineBuild(container, own);
        }
    } else {
        offlineList();
    }
}
