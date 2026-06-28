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
        bAccLRange,
        bMLRange,
        b1LRange,
        b2LRange,
        b3LRange,
        fAccL,
        fML,
        f1FocusVar,
        f1L,
        f2L,
        f3FocusVar,
        f3L,
        mAccLRange,
        mL,
        veilARange
    } = themeParams;

    const bAccL = pickFromRange(accentBrightening, bAccLRange);
    const bML = pickFromRange(dynamicRange, bMLRange);
    const b1L = pickFromRange(dynamicRange, b1LRange);
    const b2L = pickFromRange(dynamicRange, b2LRange);
    const b3L = pickFromRange(dynamicRange, b3LRange);
    const mAccL = pickFromRange(accentBrightening, mAccLRange);
    const veilA = pickFromRange(dynamicRange, veilARange);

    document.querySelector('.level[data-name="b1"]').style.setProperty('left', `${b1L}%`);
    document.querySelector('.level[data-name="b2"]').style.setProperty('left', `${b2L}%`);
    document.querySelector('.level[data-name="b3"]').style.setProperty('left', `${b3L}%`);
    document.querySelector('.level[data-name="b_m"]').style.setProperty('left', `${bML}%`);
    document.querySelector('.level[data-name="f1"]').style.setProperty('left', `${f1L}%`);
    document.querySelector('.level[data-name="f2"]').style.setProperty('left', `${f2L}%`);
    document.querySelector('.level[data-name="f3"]').style.setProperty('left', `${f3L}%`);
    document.querySelector('.level[data-name="f_m"]').style.setProperty('left', `${fML}%`);
    document.querySelector('.level[data-name="m"]').style.setProperty('left', `${mL}%`);

    document.querySelector('.tone .monochrome[data-name="b1"]').style.setProperty('background', `oklch(${b1L}% 0% 0)`);
    document.querySelector('.tone .monochrome[data-name="b2"]').style.setProperty('background', `oklch(${b2L}% 0% 0)`);
    document.querySelector('.tone .monochrome[data-name="b3"]').style.setProperty('background', `oklch(${b3L}% 0% 0)`);
    document.querySelector('.tone .monochrome[data-name="b_acc"]').style.setProperty('background', `oklch(${bAccL}% 0% 0)`);
    document.querySelector('.tone .monochrome[data-name="b_m"]').style.setProperty('background', `oklch(${bML}% 0% 0)`);
    document.querySelector('.tone .monochrome[data-name="f1"]').style.setProperty('background', `oklch(${f1L}% 0% 0)`);
    document.querySelector('.tone .monochrome[data-name="f2"]').style.setProperty('background', `oklch(${f2L}% 0% 0)`);
    document.querySelector('.tone .monochrome[data-name="f3"]').style.setProperty('background', `oklch(${f3L}% 0% 0)`);
    document.querySelector('.tone .monochrome[data-name="f_m"]').style.setProperty('background', `oklch(${fML}% 0% 0)`);
    document.querySelector('.tone .monochrome[data-name="m"]').style.setProperty('background', `oklch(${mL}% 0% 0)`);
    document.querySelector('.tone .monochrome[data-name="m_acc"]').style.setProperty('background', `oklch(${mAccL}% 0% 0)`);

    const set = (key, value) => document.body.style.setProperty(key, value);

    set('--b-overlay', oklch(b1L, baseChroma * chromaAttenuator(b1L), baseHue, 100 - backgroundAlpha));
    set('--b-acc', oklch(bAccL, accentChroma !== null ? accentChroma : baseChroma * chromaAttenuator(bAccL), accentHue ?? baseHue));
    set('--b-acc-80', oklch(bAccL, accentChroma !== null ? accentChroma : baseChroma * chromaAttenuator(bAccL), accentHue ?? baseHue, 80));
    set('--b-m', oklch(bML, baseChroma * chromaAttenuator(bML), baseHue));
    set('--b1', oklch(b1L, baseChroma * chromaAttenuator(b1L), baseHue));
    set('--b1-90', oklch(b1L, baseChroma * chromaAttenuator(b1L), baseHue, 90));
    set('--b1-80', oklch(b1L, baseChroma * chromaAttenuator(b1L), baseHue, 80));
    set('--b2', oklch(b2L, baseChroma * chromaAttenuator(b2L), baseHue));
    set('--b2-80', oklch(b2L, baseChroma * chromaAttenuator(b2L), baseHue, 80));
    set('--b3', oklch(b3L, baseChroma * chromaAttenuator(b3L), baseHue));
    set('--f-acc', oklch(fAccL, 0, 0));
    set('--f-m', oklch(fML, baseChroma * chromaAttenuator(fML), baseHue));
    set('--f1', oklch(f1L, baseChroma * chromaAttenuator(f1L), baseHue));
    set('--f1-focus', `var(${f1FocusVar})`);
    set('--f1-veil', oklch(f1L, 0, 0, veilA));
    set('--f2', oklch(f2L, baseChroma * chromaAttenuator(f2L), baseHue));
    set('--f3', oklch(f3L, baseChroma * chromaAttenuator(f3L), baseHue));
    set('--f3-focus', `var(${f3FocusVar})`);
    set('--m', oklch(mL, baseChroma * chromaAttenuator(mL), baseHue));
    set('--m-acc', oklch(mAccL, accentChroma !== null ? accentChroma : baseChroma * chromaAttenuator(mAccL), accentHue ?? baseHue));
    set('--m-acc-80', oklch(mAccL, accentChroma !== null ? accentChroma : baseChroma * chromaAttenuator(mAccL), accentHue ?? baseHue, 80));

    set('--f1-theming-widget', oklch(f1L, 0, 0));
    set('--f2-theming-widget', oklch(f2L, 0, 0));
    set('--b1-theming-widget', oklch(b1L, 0, 0));
    set('--b1-80-theming-widget', oklch(b1L, 0, 0, 90));
    set('--b2-80-theming-widget', oklch(b2L, 0, 0, 90));
    set('--m-theming-widget', oklch(mL, 0, 0, 90));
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
