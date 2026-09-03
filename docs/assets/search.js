const SEARCH_MESSAGE = 'Begin typing to search';

const rootPrefix = document.querySelector('.search').dataset.rootPrefix;
const searchButton = document.querySelector('.open_search');
const searchDialog = document.querySelector('.search');
const searchInner = document.querySelector('.search .inner');
const searchInput = document.querySelector('.search input');
const searchResults = document.querySelector('.search .results');

let searchMessage;

function closeSearch(clear = false) {
    searchDialog.close();

    if (clear) {
        searchInput.value = '';
    }
}

function initSearch() {
    for (const item of searchItems) {
        const link = document.createElement('a');

        link.addEventListener('click', () => closeSearch(true));

        link.href = `${rootPrefix}${item.url}`;
        link.style.display = 'none';

        const title = document.createElement('span');
        title.textContent = item.title;
        link.append(title);

        if (item.setting) {
            const settingBadge = document.createElement('span');
            settingBadge.classList.add('badge');

            if (item.setting === 'defaultable') {
                settingBadge.classList.add('defaultable');
                settingBadge.textContent = 'Default-able';
            } else if (item.setting === 'local') {
                settingBadge.classList.add('local');
                settingBadge.textContent = 'Local-only';
            } else if (item.setting === 'universal') {
                settingBadge.classList.add('universal');
                settingBadge.textContent = 'Universal';
            }

            link.append(settingBadge);
        }

        const section = document.createElement('span');
        section.textContent = item.section;
        link.append(section);

        item.element = link;

        searchResults.append(link);
    }

    searchMessage = document.createElement('div');
    searchMessage.textContent = SEARCH_MESSAGE;
    searchResults.append(searchMessage);
}

function openSearch() {
    if (!searchResults.childElementCount) {
        initSearch();
    }

    searchDialog.showModal();
}

function search(query) {
    const tokens = query.split(/\s+/);

    if (!tokens.some(token => token.length >= 2)) {
        for (const item of searchItems) {
            item.element.style.display = 'none';
        }

        searchMessage.textContent = SEARCH_MESSAGE;
        searchMessage.style.display = null;
    } else {
        const regexes = tokens
            .map(token => new RegExp(token.replace(/[.*+?^${}()|[\]\\]/g, '\\$&'), 'i'));

        let anyShown = false;

        for (const item of searchItems) {
            const show = regexes.every(regex => regex.test(item.title));
            item.element.style.display = show ? null : 'none';
            anyShown ||= show;
        }

        if (anyShown) {
            searchMessage.style.display = 'none';
        } else {
            searchMessage.textContent = 'Nothing found';
            searchMessage.style.display = null;
        }
    }
}

window.addEventListener('keydown', event => {
    if ((event.key === 's' || event.key === 'S') && !searchDialog.open) {
        openSearch();
        event.preventDefault();
    }
});

searchDialog.addEventListener('click', event => {
    if (!searchInner.contains(event.target)) {
        closeSearch(true);
    }
});

searchDialog.addEventListener('keydown', event => {
    if (event.key === 'Escape') {
        if (searchInput.value === '') {
            closeSearch();
        } else {
            searchInput.value = '';
            search('');
            searchInput.focus();
        }

        event.preventDefault();
    }
});

searchButton.addEventListener('click', () => openSearch());

searchInput.addEventListener('input', () => {
    const query = searchInput.value.trim();
    search(query);
});
