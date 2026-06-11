const browser = document.querySelector('#browser');
const browseButtonFooter = document.querySelector('footer button.browse');
const browseButtonHeader = document.querySelector('header button.browse');

const browseResults = browser.querySelector('#results');
const closeButton = browser.querySelector('button');
const searchField = browser.querySelector('input');
const statusField = browser.querySelector('[role="status"]');

const indexSuffix = window.location.pathname.endsWith('index.html') ? 'index.html' : '';
const rootPrefix = browser.dataset.rootPrefix;

function truncateArtistList(artists, othersLink)  {
    const MAX_CHARS = 40;

    const artistsMapped = artists
        .map(artistName => {
            for (const artist of ARTISTS) {
                if (artist.name === artistName || artist.aliases?.includes(artistName)) {
                    return artist;
                }
            }

            return { name: artistName };
        });

    if (artistsMapped.length > 2) {
        const nameChars = artistsMapped.reduce((sum, artist) => sum + artist.name.length, 0);
        const separatorChars = (artistsMapped.length - 1) * 2; // All separating ", " between the artists

        if (nameChars + separatorChars > MAX_CHARS) {
            // Here we have more than two artists, we have a char limit, and
            // we cannot fit all artists within the limit, thus we truncate
            // the list. We show at least one artist, then as many additional
            // ones as fit, e.g. "[artist],[artist] and others"
            let charsUsed = 0;

            const truncatedArtists = artistsMapped
                .filter(artist => {
                    if (charsUsed === 0) {
                        charsUsed += artist.name.length;
                        return true;
                    }

                    charsUsed += artist.name.length;
                    return charsUsed < MAX_CHARS;
                });

            const rArtists = truncatedArtists
                .map(artist => {
                    const url = artist.externalPage ?? `${rootPrefix}${artist.url}${indexSuffix}`;
                    return `<a href="${url}">${artist.name}</a>`;
                })
                .join(", ");

            return BROWSER_JS_T.xxxAndOthers(rArtists, othersLink);
        }
    }

    return artistsMapped
        .map(artist => {
            const url = artist.externalPage ?? `${rootPrefix}${artist.url}${indexSuffix}`;
            return `<a href="${url}">${artist.name}</a>`;
        })
        .join(", ");
}

function appendMultitrack(release) {
    const multitrackPagePath = rootPrefix + release.pagePrefix + indexSuffix;

    let imgMultitrack;
    if (release.coverPath) {
        imgMultitrack = document.createElement('img');
        imgMultitrack.src = rootPrefix + release.coverPath;
    } else {
        imgMultitrack = document.createElement('span');
        imgMultitrack.classList.add('placeholder');
    }

    const aText = document.createElement('a');
    aText.href = multitrackPagePath;

    const aImage = aText.cloneNode(true);
    aImage.tabIndex = -1;
    aImage.appendChild(imgMultitrack);

    aText.dataset.searchable = 'true';
    aText.textContent = release.title;

    const details = document.createElement('div');
    details.appendChild(aText);

    if (release.artists) {
        const artists = document.createElement('div');
        artists.classList.add('artists');
        artists.innerHTML = truncateArtistList(release.artists, multitrackPagePath);
        details.appendChild(artists);
    }

    const row = document.createElement('div');

    row.dataset.release = '';

    row.appendChild(aImage);
    row.appendChild(details);

    browseResults.appendChild(row);

    for (const track of release.tracks) {
        appendTrack(track, imgMultitrack);
    }
}

function appendTrack(track, imgMultitrack) {
    const trackPagePath = rootPrefix + track.pagePrefix + indexSuffix;

    let imgTrack;
    if (track.coverPath) {
        imgTrack = document.createElement('img');
        imgTrack.src = rootPrefix + track.coverPath;
    } else if (imgMultitrack) {
        imgTrack = imgMultitrack.cloneNode(true);
    } else {
        imgTrack = document.createElement('span');
        imgTrack.classList.add('placeholder');
    }

    const aTitle = document.createElement('a');
    aTitle.href = trackPagePath;

    const aImage = aTitle.cloneNode(true);
    aImage.tabIndex = -1;
    aImage.appendChild(imgTrack);

    aTitle.dataset.searchable = 'true';
    aTitle.textContent = track.title;

    const details = document.createElement('div');

    if (track.number) {
        const number = document.createElement('span');
        number.classList.add('number');
        number.textContent = track.number;

        details.appendChild(number);
    }

    details.appendChild(aTitle);

    if (track.artists) {
        const artists = document.createElement('div');
        artists.classList.add('artists');
        artists.innerHTML = truncateArtistList(track.artists, trackPagePath);
        details.appendChild(artists);
    }

    const row = document.createElement('div');
    row.appendChild(aImage);
    row.appendChild(details);

    if (imgMultitrack) {
        row.style.setProperty('display', 'none');
    } else {
        row.dataset.release = '';
    }

    browseResults.appendChild(row);
}

for (const release of RELEASES) {
    if (release.multitrack) {
        appendMultitrack(release);
    } else {
        appendTrack(release);
    }
}

for (const artist of ARTISTS) {
    const aText = document.createElement('a');

    const url = artist.externalPage ?? `${rootPrefix}${artist.url}${indexSuffix}`;
    aText.href = url;

    let imageArtist;
    if (artist.image) {
        imageArtist = document.createElement('img');
        imageArtist.classList.add('crop');
        imageArtist.src = rootPrefix + artist.url + artist.image;
    } else {
        imageArtist = document.createElement('span');
        imageArtist.classList.add('placeholder');
    }

    const aImage = aText.cloneNode(true);
    aImage.tabIndex = -1;
    aImage.appendChild(imageArtist);

    aText.dataset.searchable = 'true';
    aText.textContent = artist.name;

    const details = document.createElement('div');
    details.appendChild(aText);

    const row = document.createElement('div');
    row.appendChild(aImage);
    row.appendChild(details);
    browseResults.appendChild(row);
}

function hideBrowser() {
    const browseButton = browseButtonFooter.ariaExpanded === 'true'
        ? browseButtonFooter
        : browseButtonHeader;

    browser.classList.remove('active');
    browseButton.setAttribute('aria-expanded', 'false');
    searchField.value = '';
    statusField.removeAttribute('aria-label');
    statusField.textContent = '';
    for (const result of browseResults.children) {
        const display = result.dataset.track === undefined;
        result.style.setProperty('display', display ? null : 'none');
    }
    browseButton.focus();
}

function showBrowser(browseButton) {
    browser.classList.add('active');
    browseButton.setAttribute('aria-expanded', 'true');
    searchField.focus();
    statusField.setAttribute('aria-label', BROWSER_JS_T.showingFeaturedItems);
    statusField.textContent = '';
}

// When the browse/search modal is open and focus moves outside the page
// entirely (e.g. to the addressbar) but then re-enters the page, we need
// to make sure that it returns back to the browse/search modal (instead of
// to an obscured element in the main body)
document.body.addEventListener('focusin', event => {
    if (browser.classList.contains('active') && !browser.contains(event.target)) {
        searchField.focus();
    }
});

browser.addEventListener('focusout', event => {
    if (browser.classList.contains('active') && event.relatedTarget && !browser.contains(event.relatedTarget)) {
        hideBrowser();
    }
});

browser.addEventListener('keydown', event => {
    if (event.key === 'Escape') {
        event.preventDefault();
        hideBrowser();
    }
});

browseButtonFooter.addEventListener('click', () => showBrowser(browseButtonFooter));
browseButtonHeader.addEventListener('click', () => showBrowser(browseButtonHeader));

closeButton.addEventListener('click', hideBrowser);

searchField.addEventListener('input', () => {
    const query = searchField.value.trim();

    if (query.length) {
        const regexp = new RegExp(query.replace(/[.*+?^${}()|[\]\\]/g, '\\$&'), 'i');
        let shown = 0;

        for (const element of browseResults.children) {
            const title = element.querySelector('[data-searchable]').textContent;
            const display = regexp.test(title);
            element.style.setProperty('display', display ? null : 'none');
            if (display) { shown += 1; }
        }

        if (shown === 0) {
            statusField.removeAttribute('aria-label');
            statusField.textContent = BROWSER_JS_T.nothingFoundForXxx(query);
        } else {
            statusField.setAttribute('aria-label', BROWSER_JS_T.showingXxxResultsForXxx(shown, query));
            statusField.textContent = '';
        }
    } else {
        for (const element of browseResults.children) {
            const display = element.dataset.release !== undefined;
            element.style.setProperty('display', display ? null : 'none');
        }

        statusField.setAttribute('aria-label', BROWSER_JS_T.showingFeaturedItems);
        statusField.textContent = '';
    }
});
