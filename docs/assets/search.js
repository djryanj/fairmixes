const rootPrefix = document.querySelector('.search').dataset.rootPrefix;
const searchInput = document.querySelector('.search input');
const searchResults = document.querySelector('.search div');

let searchMessage;

function initSearch() {
    for (const item of searchItems) {
        const link = document.createElement('a');
        link.href = `${rootPrefix}${item.url}`;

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
    searchMessage.style.display = 'none';
    searchResults.append(searchMessage);
}

function search(query) {
    if (query.length) {
        const tokens = query.split(/\s+/);

        if (!tokens.some(token => token.length >= 2)) {
            for (const item of searchItems) {
                item.element.style.display = 'none';
            }

            searchMessage.textContent = 'Enter at least 2 characters';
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

        searchResults.classList.add('active');
    } else {
        searchResults.classList.remove('active');
    }
}

window.addEventListener('keydown', event => {
    if (
        document.activeElement !== searchInput &&
        (event.key === 's' || event.key === 'S')
    ) {
        searchInput.focus();
        event.preventDefault();
    }
});

searchInput.addEventListener('input', event => {
    if (!searchResults.childElementCount) {
        initSearch();
    }

    const query = searchInput.value.trim();

    search(query);
});

searchInput.addEventListener('keydown', event => {
    if (event.key === 'Escape') {
        if (searchInput.value === '') {
            searchInput.blur();
        } else {
            searchInput.value = '';
            search('');
        }
    }
});
