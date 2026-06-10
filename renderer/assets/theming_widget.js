const supportedColorSchemes = document.querySelector('meta[name=color-scheme]').content;

let theme;

if (supportedColorSchemes === 'dark' || supportedColorSchemes === 'light') {
    // In this case adaptive theming is off, so we can just work with a
    // single, static theme
    theme = supportedColorSchemes;
} else {
    // In this case adaptive theming is on, so we determine what the current
    // preferred or pinned theme is, and register watchers/hook to update
    // this later at runtime. This notably interacts with our
    // adaptive_theme.js implementation, so make sure to keep the two in
    // sync.

    const PREFERS_DARK_COLOR_SCHEME = matchMedia('(prefers-color-scheme: dark)');

    function preferredColorScheme() {
        return PREFERS_DARK_COLOR_SCHEME.matches ? 'dark' : 'light';
    }

    let pinnedTheme = localStorage.getItem('FAIRCAMP_PINNED_THEME');

    theme = pinnedTheme || preferredColorScheme();

    PREFERS_DARK_COLOR_SCHEME.addEventListener('change', ({ matches }) => {
        if (!pinnedTheme) {
            theme = matches ? 'dark' : 'light';
            updateState(true);
        }
    });

    // Register a hook that (if present) adaptive_theme.js calls to notify us of a
    // theme being pinned/unpinned
    window.themingWidgetNotifyPinned = newPinnedTheme => {
        pinnedTheme = newPinnedTheme;

        if (pinnedTheme) {
            theme = pinnedTheme;
        } else {
            theme = preferredColorScheme();
        }

        updateState(true);
    };
}

const OPTIONS_MAP = {
    accentBrightening: {
        defaultValue: 50,
        key: 'accent_brightening',
        label: 'Accent Brightening',
        range: [0, 100],
        tooltip: 'Controls additional brightening for accent elements (0-100%, Default 50%)',
        unit: '%'
    },
    accentChroma: {
        defaultValue: null,
        key: 'accent_chroma',
        label: 'Accent Chroma',
        range: [0, 100],
        tooltip: 'Sets the chroma (colorfulness) for accent elements (0-100%, Default 0%)',
        unit: '%'
    },
    accentHue: {
        defaultValue: null,
        key: 'accent_hue',
        label: 'Accent Hue',
        range: [0, 360],
        tooltip: 'Sets the hue (color) for accent elements (0-360 degrees, Default 0)'
    },
    backgroundAlpha: {
        defaultValue: 10,
        key: 'background_alpha',
        label: 'Background Alpha',
        range: [0, 100],
        tooltip: 'Sets the background alpha (opaqueness) of the background image, if there is one (0-100%, Default 10%)',
        unit: '%'
    },
    baseChroma: {
        defaultValue: 0,
        key: 'base_chroma',
        label: 'Base Chroma',
        range: [0, 100],
        tooltip: 'Sets the base chroma (colorfulness) of the theme (0-100%, Default 0%)',
        unit: '%'
    },
    baseHue: {
        defaultValue: 0,
        key: 'base_hue',
        label: 'Base Hue',
        range: [0, 360],
        tooltip: 'Sets the base hue (color) of the theme (0-360 degrees, Default 0)'
    },
    dynamicRange: {
        defaultValue: 0,
        key: 'dynamic_range',
        label: 'Dynamic Range',
        range: [0, 100],
        tooltip: 'Controls how far the dynamic range of this theme extends towards black (with a dark base) or white (with a light base) (0-100%, Default 0%)',
        unit: '%'
    }
};

const OPTIONS = [
    OPTIONS_MAP.accentBrightening,
    OPTIONS_MAP.accentChroma,
    OPTIONS_MAP.accentHue,
    OPTIONS_MAP.backgroundAlpha,
    OPTIONS_MAP.baseChroma,
    OPTIONS_MAP.baseHue,
    OPTIONS_MAP.dynamicRange
];

// We persist and retrieve custom theme configurations in the theming widget
// across the scope of one theme (with the stylesheet filename being the
// key). For instance, if the entire site uses the same theme (from a build
// perspective), the theming widget will alter and remember the appearance of
// the theme across the entire site. If there is a seperate theme set on an
// artist page, that artist page's theme can be seperately experimented
// with – the theming widget will store modifications for both themes
// separately, and retrieve the right one for the current page.
const storageKey = `FAIRCAMP_THEMING_WIDGET_${BUILD_OPTIONS.stylesheetFilename}`;

const snapshotJson = window.localStorage.getItem(storageKey);
const snapshot = snapshotJson ? JSON.parse(snapshotJson) : null;

// Every time a new build is made, all snapshots of the theming widget are
// discarded, and build time is the marker to determine a new build has
// happened.
if (snapshot && snapshot.buildInvocationTime === BUILD_OPTIONS.buildInvocationTime) {
    for (const option of OPTIONS) {
        option.value = {
            dark: snapshot.dark[option.key],
            light: snapshot.light[option.key],
        };
    }
} else {
    for (const option of OPTIONS) {
        option.value = {
            dark: BUILD_OPTIONS.dark[option.key],
            light: BUILD_OPTIONS.light[option.key],
        };
    }
}

let persistTimeout = null;
function persistDebounced() {
    if (persistTimeout) { clearTimeout(persistTimeout); }

    persistTimeout = setTimeout(
        () => {
            const dark = {};
            const light = {};

            for (const option of OPTIONS) {
                dark[option.key] = option.value.dark;
                light[option.key] = option.value.light;
            }

            const snapshot = {
                buildInvocationTime: BUILD_OPTIONS.buildInvocationTime,
                dark,
                light,
                stylesheetFilename: BUILD_OPTIONS.stylesheetFilename
            };

            persistTimeout = null;
            window.localStorage.setItem(storageKey, JSON.stringify(snapshot));
        },
        250
    );
}

const customizations = document.querySelector('.manifest');

customizations.addEventListener('mousedown', event => {
    // Middle click
    if (event.button === 1) {
        event.preventDefault();
        document.querySelector('.theming_widget').classList.toggle('advanced');
    }
});

function chromaAttenuator(lightness) {
    const RAMP = 50;
    const shape = attenuator => Math.sin(attenuator * (Math.PI / 2));
    if (lightness < RAMP) {
        const attenuator = lightness / RAMP; // 0.0 (full attenuation) - 1.0 (no attenuation)
        return shape(attenuator);
    } else if (lightness > 100 - RAMP) {
        const attenuator = (100 - lightness) / RAMP; // 1.0 (no attenuation) - 0.0 (full attenuation)
        return shape(attenuator);
    } else {
        return 1;
    }
}

// Return a css oklch declaration for the passed lcha values
function oklch(l, c, h, a) {
    if (a === undefined) {
        return `oklch(${l}% ${c}% ${h})`;
    } else {
        return `oklch(${l}% ${c}% ${h} / ${a}%)`;
    }
}

// Given x percent (0-100), return the value that lies x percent on the
// numerical spectrum going from range[0] to range[1]. For instance, 50% on
// the range [0, 42] is 21.
function pickFromRange(percent, range) {
    return range[0] + (percent / 100) * (range[1] - range[0]);
}

function updateCssVariables() {
    const themeParams = theme === 'dark' ? DARK_THEME : LIGHT_THEME;

    const accentBrightening = OPTIONS_MAP.accentBrightening.value[theme];
    const accentChroma = OPTIONS_MAP.accentChroma.value[theme];
    const accentHue = OPTIONS_MAP.accentHue.value[theme];
    const backgroundAlpha = OPTIONS_MAP.backgroundAlpha.value[theme];
    const baseChroma = OPTIONS_MAP.baseChroma.value[theme];
    const baseHue = OPTIONS_MAP.baseHue.value[theme];
    const dynamicRange = OPTIONS_MAP.dynamicRange.value[theme];

    const {
        bg1LRange,
        bg2LRange,
        bg3LRange,
        bgAccLRange,
        bgMgLRange,
        fg1FocusVar,
        fg1L,
        fg2L,
        fg3FocusVar,
        fg3L,
        fgAccL,
        fgMgL,
        mgAccLRange,
        mgL,
        veilARange
    } = themeParams;

    const bg1L = pickFromRange(dynamicRange, bg1LRange);
    const bg2L = pickFromRange(dynamicRange, bg2LRange);
    const bg3L = pickFromRange(dynamicRange, bg3LRange);
    const bgAccL = pickFromRange(accentBrightening, bgAccLRange);
    const bgMgL = pickFromRange(dynamicRange, bgMgLRange);
    const mgAccL = pickFromRange(accentBrightening, mgAccLRange);
    const veilA = pickFromRange(dynamicRange, veilARange);

    document.querySelector('.level[data-name="bg_1"]').style.setProperty('left', `${bg1L}%`);
    document.querySelector('.level[data-name="bg_2"]').style.setProperty('left', `${bg2L}%`);
    document.querySelector('.level[data-name="bg_3"]').style.setProperty('left', `${bg3L}%`);
    document.querySelector('.level[data-name="bg_mg"]').style.setProperty('left', `${bgMgL}%`);
    document.querySelector('.level[data-name="fg_1"]').style.setProperty('left', `${fg1L}%`);
    document.querySelector('.level[data-name="fg_2"]').style.setProperty('left', `${fg2L}%`);
    document.querySelector('.level[data-name="fg_3"]').style.setProperty('left', `${fg3L}%`);
    document.querySelector('.level[data-name="fg_mg"]').style.setProperty('left', `${fgMgL}%`);
    document.querySelector('.level[data-name="mg"]').style.setProperty('left', `${mgL}%`);

    document.querySelector('.tone .monochrome[data-name="bg_1"]').style.setProperty('background', `oklch(${bg1L}% 0% 0)`);
    document.querySelector('.tone .monochrome[data-name="bg_2"]').style.setProperty('background', `oklch(${bg2L}% 0% 0)`);
    document.querySelector('.tone .monochrome[data-name="bg_3"]').style.setProperty('background', `oklch(${bg3L}% 0% 0)`);
    document.querySelector('.tone .monochrome[data-name="bg_acc"]').style.setProperty('background', `oklch(${bgAccL}% 0% 0)`);
    document.querySelector('.tone .monochrome[data-name="bg_mg"]').style.setProperty('background', `oklch(${bgMgL}% 0% 0)`);
    document.querySelector('.tone .monochrome[data-name="fg_1"]').style.setProperty('background', `oklch(${fg1L}% 0% 0)`);
    document.querySelector('.tone .monochrome[data-name="fg_2"]').style.setProperty('background', `oklch(${fg2L}% 0% 0)`);
    document.querySelector('.tone .monochrome[data-name="fg_3"]').style.setProperty('background', `oklch(${fg3L}% 0% 0)`);
    document.querySelector('.tone .monochrome[data-name="fg_mg"]').style.setProperty('background', `oklch(${fgMgL}% 0% 0)`);
    document.querySelector('.tone .monochrome[data-name="mg"]').style.setProperty('background', `oklch(${mgL}% 0% 0)`);
    document.querySelector('.tone .monochrome[data-name="mg_acc"]').style.setProperty('background', `oklch(${mgAccL}% 0% 0)`);

    const set = (key, value) => document.body.style.setProperty(key, value);

    set('--bg-overlay', oklch(bg1L, baseChroma * chromaAttenuator(bg1L), baseHue, 100 - backgroundAlpha));
    set('--bg-1', oklch(bg1L, baseChroma * chromaAttenuator(bg1L), baseHue));
    set('--bg-1-90', oklch(bg1L, baseChroma * chromaAttenuator(bg1L), baseHue, 90));
    set('--bg-1-80', oklch(bg1L, baseChroma * chromaAttenuator(bg1L), baseHue, 80));
    set('--bg-2', oklch(bg2L, baseChroma * chromaAttenuator(bg2L), baseHue));
    set('--bg-2-80', oklch(bg2L, baseChroma * chromaAttenuator(bg2L), baseHue, 80));
    set('--bg-3', oklch(bg3L, baseChroma * chromaAttenuator(bg3L), baseHue));
    set('--bg-acc', oklch(bgAccL, accentChroma !== null ? accentChroma : baseChroma * chromaAttenuator(bgAccL), accentHue ?? baseHue));
    set('--bg-acc-80', oklch(bgAccL, accentChroma !== null ? accentChroma : baseChroma * chromaAttenuator(bgAccL), accentHue ?? baseHue, 80));
    set('--bg-mg', oklch(bgMgL, baseChroma * chromaAttenuator(bgMgL), baseHue));
    set('--fg-1', oklch(fg1L, baseChroma * chromaAttenuator(fg1L), baseHue));
    set('--fg-1-focus', `var(${fg1FocusVar})`);
    set('--fg-1-veil', oklch(fg1L, 0, 0, veilA));
    set('--fg-2', oklch(fg2L, baseChroma * chromaAttenuator(fg2L), baseHue));
    set('--fg-3', oklch(fg3L, baseChroma * chromaAttenuator(fg3L), baseHue));
    set('--fg-3-focus', `var(${fg3FocusVar})`);
    set('--fg-acc', oklch(fgAccL, 0, 0));
    set('--fg-mg', oklch(fgMgL, baseChroma * chromaAttenuator(fgMgL), baseHue));
    set('--mg', oklch(mgL, baseChroma * chromaAttenuator(mgL), baseHue));
    set('--mg-acc', oklch(mgAccL, accentChroma !== null ? accentChroma : baseChroma * chromaAttenuator(mgAccL), accentHue ?? baseHue));
    set('--mg-acc-80', oklch(mgAccL, accentChroma !== null ? accentChroma : baseChroma * chromaAttenuator(mgAccL), accentHue ?? baseHue, 80));

    set('--fg-1-theming-widget', oklch(fg1L, 0, 0));
    set('--fg-2-theming-widget', oklch(fg2L, 0, 0));
    set('--bg-1-theming-widget', oklch(bg1L, 0, 0));
    set('--bg-1-80-theming-widget', oklch(bg1L, 0, 0, 90));
    set('--bg-2-80-theming-widget', oklch(bg2L, 0, 0, 90));
    set('--mg-theming-widget', oklch(mgL, 0, 0, 90));
}

function updateSettings() {
    for (const option of OPTIONS) {
        const { defaultValue, unit, value } = option;

        option.input.value = value[theme] ?? option.input.min;
        option.spanValue.textContent = `${value[theme] ?? 'None'}${value[theme] !== null && unit ? unit : ''}${value[theme] === defaultValue ? ' (Default)' : ''}`;
    }
}

function updateState(includeSettings = false) {
    updateCssVariables();
    updateTextarea();

    if (includeSettings) {
        updateSettings();
    }
}

function updateTextarea() {
    const customized = OPTIONS
        .filter(option => option.value[theme] !== option.defaultValue);

    let message = '';

    if (customized.length === 0) {
        message += 'Tip:\n'
        message += '- Middle-click a slider to reset its value\n'
        message += '- Middle-click this text area to toggle advanced tooling\n'
    } else {
        message += '> Copy these customizations to a manifest\n';
        message += `theme.${theme}:\n`
        message += customized.map(option => `${option.key} = ${option.value[theme]}`).join('\n');
    }

    customizations.value = message;
}

for (const option of OPTIONS) {
    const { defaultValue, label, key, range, tooltip, unit, value } = option;

    // Access through option.value (rather than value directly) is
    // intentional (due to later evaluation context of this function)
    const valueLabel = () => `${option.value[theme] ?? 'None'}${option.value[theme] !== null && unit ? unit : ''}${option.value[theme] === defaultValue ? ' (Default)' : ''}`;

    const spanValue = document.createElement('span');

    spanValue.classList.add('value');
    spanValue.textContent = valueLabel();

    const input = document.createElement('input');

    input.min = defaultValue === null ? range[0] - 1 : range[0];
    input.max = range[1];
    input.title = tooltip;
    input.type = 'range';

    input.value = value[theme] ?? input.min;

    input.addEventListener('mousedown', event => {
        // Middle click
        if (event.button === 1) {
            event.preventDefault();
            option.value[theme] = defaultValue;

            input.value = option.value[theme] ?? input.min;

            updateState();

            spanValue.textContent = valueLabel();

            persistDebounced();
        }
    });

    input.addEventListener('input', () => {
        if (input.valueAsNumber < range[0]) {
            option.value[theme] = null;
        } else {
            option.value[theme] = input.valueAsNumber;
        }

        updateState();

        spanValue.textContent = valueLabel();

        persistDebounced();
    });

    const spanLabel = document.createElement('span');

    spanLabel.classList.add('label');
    spanLabel.textContent = label;
    spanLabel.title = tooltip;

    const div = document.createElement('div');

    div.classList.add('option');
    div.dataset.name = key;
    div.appendChild(spanLabel);
    div.appendChild(input);
    div.appendChild(spanValue);

    document.querySelector('.theming_widget .controls').appendChild(div);

    option.input = input;
    option.spanValue = spanValue;
}

updateState();
