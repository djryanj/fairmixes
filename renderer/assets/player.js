// Constants used in drawing the waveform svgs
const BREAKPOINT_REDUCED_WAVEFORM_REM = 20;
const TRACK_HEIGHT_EM = 1.5;
const WAVEFORM_PADDING_EM = 0.3;
const WAVEFORM_HEIGHT = TRACK_HEIGHT_EM - WAVEFORM_PADDING_EM * 2.0;
const WAVEFORM_WIDTH_PADDING_REM = 5;
const WAVEFORM_WIDTH_TOLERANCE_REM = 2.5;

const loadingIcon = document.querySelector('#loading_icon').content;
const pauseIcon = document.querySelector('#pause_icon').content;
const playIcon = document.querySelector('#play_icon').content;

const listenButton = document.querySelector('button.listen');
const listenButtonIcon = document.querySelector('button.listen .icon');
const listenButtonLabel = document.querySelector('button.listen .label');

// There is always an active track (so this is guaranteed to be available
// after the respective intialization routines have completed). "active"
// refers to various states, but it generally indicates that the track is
// selected for being played back, open in the docked player, in the process
// of loading/seeking, or already being played back. Conversely, any not
// active track is guaranteed to be cleaned up in terms of its state, i.e.
// not being played back, not being displayed (in a place where it needs
// track-specific clean-up), not running asynchronous routines (that don't
// clean themselves up invisibly when they finish), etc. Differentiation of
// the exact state of an active track happens through properties that are set
// on it, see the respective parts in the code.
let activeTrack;

const tracks = [];

const dockedPlayerContainer = document.querySelector('.docked_player');
const dockedPlayer = {
    container: dockedPlayerContainer,
    currentTime: dockedPlayerContainer.querySelector('.time .current'),
    nextTrackButton: dockedPlayerContainer.querySelector('button.next_track'),
    number: dockedPlayerContainer.querySelector('.number'),
    playbackButton: dockedPlayerContainer.querySelector('button.playback'),
    progress: dockedPlayerContainer.querySelector('.progress'),
    speedButton: dockedPlayerContainer.querySelector('button.speed'),
    speedMultiplier: dockedPlayerContainer.querySelector('button.speed .multiplier'),
    status: document.querySelector('.docked_player_status'),
    timeline: dockedPlayerContainer.querySelector('.timeline'),
    timelineInput: dockedPlayerContainer.querySelector('.timeline input'),
    titleWrapper: dockedPlayerContainer.querySelector('.title_wrapper'),
    totalTime: dockedPlayerContainer.querySelector('.time .total'),
    volume: {
        container: dockedPlayerContainer.querySelector('.volume'),
        knob: dockedPlayerContainer.querySelector('.volume button'),
        knobSvgTitle: dockedPlayerContainer.querySelector('.volume button svg title'),
        slider: dockedPlayerContainer.querySelector('.volume .slider'),
        sliderInput: dockedPlayerContainer.querySelector('.volume .slider input'),
        sliderSvg: dockedPlayerContainer.querySelector('.volume .slider svg')
    }
};

let globalUpdatePlayHeadInterval;
// Redrawing 24 times a second is busy work for a phone, and the bar of a mix moves a pixel in minutes.
const PLAYHEAD_REDRAW_MS = 250;

// We internally manage speed as (integer) percent values to avoid having to
// deal with float rounding issues.
let speed = 100;

const volume = {
    finegrained: false,
    level: 1
};

// When a page loads we start with the assumption that the volume property on
// audio elements is read-only, but immediately run an asynchronous routine
// to determine if volume is actually mutable - if it is we register this on
// our global volume object and append a class to the volume controls
// container so that by the time the visitor initiates audio playback they
// can potentially interact with the volume controls on a fine-grained
// levels. The reason for this quirky stuff is that Apple's iOS devices
// intentionally don't allow application-level volume control and therefore
// the web audio API on these devices features a read-only volume property on
// audio elements.
let volumeProbe = new Audio();
const volumeProbeHandler = () => {
    dockedPlayer.volume.container.classList.add('finegrained');
    volume.finegrained = true;
    updateVolume(false);
    volumeProbe.removeEventListener('volumechange', volumeProbeHandler);
    volumeProbe = null;
};
volumeProbe.addEventListener('volumechange', volumeProbeHandler);
volumeProbe.volume = 0.123;

const persistedVolume = localStorage.getItem('faircampVolume');
if (persistedVolume !== null) {
    const level = parseFloat(persistedVolume);
    if (level >= 0 && level <= 1) {
        volume.level = level;
    }
}
updateVolume(false);

// While the underlying data model of the playhead (technically the invisible
// range input and visible svg representation) change granularly, we only
// trigger screenreader announcements when it makes sense - e.g. when
// focusing the range input, when seeking, when playback ends etc.
function announcePlayhead(track) {
    const valueText = `${PLAYER_JS_T.playbackPosition} ${formatTimeWrittenOut(dockedPlayer.timelineInput.value)}`;

    dockedPlayer.timelineInput.setAttribute('aria-valuetext', valueText);

    if (track.waveform) {
        track.waveform.input.setAttribute('aria-valuetext', valueText);
    }
}

// Decodes a sequence of peaks that is encoded using a custom base64 alphabet
// (A-Za-z0-9+/) into a sequence of numbers (0-63)
function decode(string) {
    const peaks = [];

    for (let index = 0; index < string.length; index++) {
        const code = string.charCodeAt(index);
        if (code >= 65 && code <= 90) { // A-Z
            peaks.push(code - 65); // 0-25
        } else if (code >= 97 && code <= 122) { // a-z
            peaks.push(code - 71); // 26-51
        } else if (code > 48 && code < 57) { // 0-9
            peaks.push(code + 4); // 52-61
        } else if (code === 43) { // +
            peaks.push(62);
        } else if (code === 48) { // /
            peaks.push(63);
        }
    }

    return peaks;
}

function formatTime(seconds) {
    if (seconds < 60) {
        return `0:${Math.floor(seconds).toString().padStart(2, '0')}`;
    } else {
        const secondsFormatted = Math.floor(seconds % 60).toString().padStart(2, '0');
        if (seconds < 3600) {
            return `${Math.floor(seconds / 60)}:${secondsFormatted}`;
        } else {
            return `${Math.floor(seconds / 3600)}:${Math.floor((seconds % 3600) / 60).toString().padStart(2, '0')}:${secondsFormatted}`;
        }
    }
}

function formatTimeWrittenOut(seconds) {
    if (seconds < 60) {
        return PLAYER_JS_T.xxxSeconds(Math.floor(seconds));
    } else {
        const secondsWrittenOut = PLAYER_JS_T.xxxSeconds(Math.floor(Math.floor(seconds % 60)));
        if (seconds < 3600) {
            return `${PLAYER_JS_T.xxxMinutes(Math.floor(seconds / 60))} ${secondsWrittenOut}`;
        } else {
            return `${PLAYER_JS_T.xxxHours(Math.floor(seconds / 3600))} ${PLAYER_JS_T.xxxMinutes(Math.floor((seconds % 3600) / 60))} ${secondsWrittenOut}`;
        }
    }
}

// In most cases, hover capability remains constant during runtime, however
// during testing in desktop browsers with device simulation and possibly in
// some edge cases in real usage, hover capability might change at runtime,
// therefore we always query this capability dynamically.
function hoverAvailable() {
    return window.matchMedia('(hover: hover)').matches;
}

// Pass a key event (e.g. keydown, keypress) and this returns whether the Alt,
// Ctrl, Meta or Shift key was pressed. We use this to blanket exclude key
// events from processing in multiple places (all our shortcuts are currently
// only bound to key events without modifier usage).
function modifierPressed(event) {
    return event.altKey || event.ctrlKey || event.metaKey || event.shiftKey;
}

// Open the docked player and update its various subelements to display the
// given track. If track.seekTo is set a seek is indicated by advancing both
// the track's own progress indicator and the docked player progress bar to
// the seek point (that seek however isn't performed yet, that's only done
// when playback is initiated).
function open(track) {
    // Unhide docked player
    document.body.classList.add('player_active');

    dockedPlayer.currentTime.textContent = formatTime(track.seekTo ?? track.audio.currentTime);
    dockedPlayer.totalTime.textContent = formatTime(track.duration);
    dockedPlayer.timelineInput.max = track.container.dataset.duration;

    if (track.artists) {
        dockedPlayer.titleWrapper.replaceChildren(track.title.cloneNode(true), track.artists.cloneNode(true));
    } else {
        dockedPlayer.titleWrapper.replaceChildren(track.title.cloneNode(true));
    }

    if (dockedPlayer.number) {
        dockedPlayer.nextTrackButton.toggleAttribute('disabled', !track.nextStreamableTrack);

        if (track.number) {
            dockedPlayer.number.textContent = track.number.textContent;
        } else {
            dockedPlayer.number.textContent = '';
        }
    }

    if (track.seekTo !== undefined && track.seekTo > 0) {
        const factor = track.seekTo / track.duration;

        dockedPlayer.progress.style.setProperty('width', `${factor * 100}%`);
        dockedPlayer.currentTime.textContent = formatTime(track.seekTo);
        dockedPlayer.timelineInput.value = track.seekTo;

        if (track.waveform) {
            track.waveform.svg.querySelector('linearGradient.playback stop:nth-child(1)').setAttribute('offset', factor);
            track.waveform.svg.querySelector('linearGradient.playback stop:nth-child(2)').setAttribute('offset', factor + 0.0001);
            track.waveform.input.value = track.seekTo;
        }
    }

    track.open = true;
}

// Parses (and validates) track/time parameters from the current url
// (e.g. https://example.com/#track=3&time=4m12s) and returns them as an
// object (e.g. { time: 252, track: [reference to track] }). Track can be
// specified as n=1 or track=1, time can be specified as t=60 or time=60, but
// also supports complex specifiers like t=1h, t=1m t=1s, t=1h1m, t=1h1m1s,
// etc. In case of no known params being present or errors being encountered
// (wrong syntax for params, out-of-bound track numbers or timecodes, etc.)
// null is returned. Note that in case of a non-null return value, there is
// always a reference to a track returned (!), i.e. if the hash specified
// only #t=60, this is interpreted as "seek to 60 seconds on the first
// track".
function parseHashParams() {
    if (location.hash.length === 0) return null;

    const params = new URLSearchParams(location.hash.substring(1));

    const timeParam = params.get('t') ?? params.get('time');
    const trackParam = params.get('n') ?? params.get('track');

    if (timeParam === null && trackParam === null) return null;

    const result = {};

    if (trackParam === null) {
        if (tracks[0].audio) {
            result.track = tracks[0];
        } else {
            return null;
        }
    } else if (trackParam.match(/^[0-9]+$/)) {
        const index = parseInt(trackParam) - 1;

        if (index < tracks.length) {
            result.track = tracks[index]
        }
    }

    if (!result.track) return null;

    if (timeParam !== null) {
        // Match all of "1", "1s", "1m" "1h" "1m1s", "1h1m1s", "1h1s", "1h1m", etc.
        const match = timeParam.match(/^(?:([0-9]+)h)?(?:([0-9]+)m)?(?:([0-9]+)s?)?$/);

        if (match) {
            result.time = 0;

            const [_, h, m, s] = match;

            if (h) { result.time += parseInt(h) * 3600; }
            if (m) { result.time += parseInt(m) * 60; }
            if (s) { result.time += parseInt(s); }

            if (result.time > result.track.duration) {
                return null;
            }
        } else {
            return null;
        }
    }

    return result;
}

// A play that does not work must not leave the button spinning, and we want to know about it: the
// reason is reported to the server (fairmixes/docs/LISTEN-TRACKING.md, `fail`).
// TEMPORARY debug build: follow one failing play through Cloudflare, Traefik, Linkerd and nginx.
// A trace id for the page load (also on every listen beacon), a path probe sent with a W3C
// traceparent at every play, and the media events of the page with their timings (milliseconds
// since the page started, ready state, network state), sent along with a failure.
// Off unless the visitor's device has the flag: open any page with ?debug=1 (?debug=0 clears it).
// Debug images (tags containing "-debug") rewrite the next line to true at build time, because the
// listeners who hit the faults cannot be asked to set a flag.
const DEBUG_BUILD = false;
let DEBUG = DEBUG_BUILD;
try {
    const requested = new URLSearchParams(location.search).get('debug');
    if (requested === '1') localStorage.setItem('fairmixesDebug', '1');
    else if (requested === '0') localStorage.removeItem('fairmixesDebug');
    DEBUG = DEBUG_BUILD || localStorage.getItem('fairmixesDebug') === '1';
} catch {}

const randomHex = bytes => Array.from(crypto.getRandomValues(new Uint8Array(bytes)), byte => byte.toString(16).padStart(2, '0')).join('');
const traceId = randomHex(16);
const timeline = [];
let probeCount = 0;

function mark(track, name) {
    if (!DEBUG) return;
    const { audio } = track;
    timeline.push(`${Math.round(performance.now())}:${name}.${audio.readyState}-${audio.networkState}`);
    if (timeline.length > 60) timeline.shift();
}

function sendPathProbe(track) {
    if (!DEBUG || probeCount >= 20) return;
    probeCount++;
    const started = performance.now();
    try {
        fetch(`/_t?s=${listenSession}&n=${probeCount}`, {
            cache: 'no-store',
            headers: { traceparent: `00-${traceId}-${randomHex(8)}-01`, 'x-fairmixes-bypass': '1' }
        })
            .then(response => mark(track, `probe${Math.round(performance.now() - started)}ms${response.status}`))
            .catch(() => mark(track, 'probefailed'));
    } catch {}
}

const START_WATCH_MS = 10000;
const STALLED_CHECK_MS = 5000;
const STALLED_CONFIRM_MS = 10000;
const STALLED_ADVANCE_S = 2;

function playRejected(track, error) {
    // An AbortError is only a newer load() or pause() superseding this play().
    if (error.name === 'AbortError') return;
    delete track.resuming;
    sendListenFailure(track, `play-rejected:${error.name}`);
    if (track.reconnecting) return;

    clearTimeout(track.startWatch);
    delete track.solicitedPlayback;
    if (track.seeking) track.seeking.cancel();
    track.playbackButtonIcon.replaceChildren(playIcon.cloneNode(true));
    dockedPlayer.playbackButton.replaceChildren(playIcon.cloneNode(true));
    listenButtonIcon.replaceChildren(playIcon.cloneNode(true));
    listenButtonLabel.textContent = idleListenLabel(track);
}

function armStartWatch(track) {
    clearTimeout(track.startWatch);
    track.startWatch = setTimeout(() => sendListenFailure(track, 'no-start'), START_WATCH_MS);
}

// Some Safari builds report the end of an Opus stream about 3 ms after "playing", with no error
// and a healthy server. Playback that ends that fast cannot be real, so the source is dropped and
// the next one (the mp3) is loaded, once per source, carrying on from where the visitor was.
// Interruptions: a phone call or the system pauses the audio and nothing tells the player. A pause
// the visitor did not ask for (every pause of ours goes through pauseRequested) is remembered, and
// when the page is back in front of the visitor (or Safari says the audio session is active again)
// the track is played on, up to three times, for ten minutes.
const INTERRUPTION_RESUME_WINDOW_MS = 10 * 60 * 1000;
const INTERRUPTION_RESUME_ATTEMPTS = 3;

function noteInterruption(track) {
    track.interrupted = { at: Date.now(), attempts: 0, position: track.audio.currentTime };
    sendListenInfo(track, `interrupted:${document.visibilityState}`);
}

function resumeAfterInterruption(trigger) {
    const track = activeTrack;
    const state = track && track.interrupted;
    if (!state || document.visibilityState !== 'visible' || !track.audio.paused) return;
    if (Date.now() - state.at > INTERRUPTION_RESUME_WINDOW_MS || state.attempts >= INTERRUPTION_RESUME_ATTEMPTS) return;

    state.attempts++;
    track.resuming = true;
    sendListenInfo(track, `resume:${trigger}`);
    play(track);
}

const INSTANT_END_MS = 500;
const SOURCE_FALLBACKS_MAX = 2;

function fallBackToNextSource(track) {
    const { audio } = track;
    if (!track.playingAt || performance.now() - track.playingAt > INSTANT_END_MS) return false;
    if (track.playedFrom > track.duration - 2) return false;
    if ((track.fallbacks ?? 0) >= SOURCE_FALLBACKS_MAX) return false;

    const sources = Array.from(audio.querySelectorAll('source'));
    const current = sources.findIndex(source => source.src === audio.currentSrc);
    if (current === -1 || current === sources.length - 1) return false;

    track.fallbacks = (track.fallbacks ?? 0) + 1;
    const next = sources[current + 1];
    sendListenFailure(track, `fallback:${new URL(next.src).pathname.split('.').pop()}`);

    sources[current].remove();
    track.seekTo = track.playedFrom > 1 ? track.playedFrom : undefined;
    audio.load();
    play(track);
    return true;
}

function play(track) {
    mark(track, 'tap');
    sendPathProbe(track);
    // Some in-app browsers reset the media element while the page is hidden.
    if (track.interrupted && track.seekTo === undefined && track.audio.currentTime < track.interrupted.position - 2) {
        track.seekTo = track.interrupted.position;
    }
    if (!track.resuming) delete track.interrupted;
    delete track.pauseRequested;

    if (!track.open) {
        open(track);

        // Announce to screenreaders that the docked player is present
        dockedPlayer.status.setAttribute('aria-label', PLAYER_JS_T.playerOpenPlayingXxx(track.title.textContent));
    }

    if (track.audio.preload !== 'auto') {
        track.audio.preload = 'auto';
        track.audio.load();
    }

    // The pause and loading icon are visually indistinguishable (until the
    // actual loading animation kicks in after 500ms), hence we right away
    // transistion to the loading icon to make the interface feel snappy,
    // even if we potentially replace it with the pause icon right after that
    // if there doesn't end up to be any loading required.
    track.playbackButtonIcon.replaceChildren(loadingIcon.cloneNode(true));
    dockedPlayer.playbackButton.replaceChildren(loadingIcon.cloneNode(true));
    listenButtonIcon.replaceChildren(loadingIcon.cloneNode(true));
    listenButtonLabel.textContent = PLAYER_JS_T.pause;

    armStartWatch(track);

    const playCallback = () => {
        // On apple devices and browsers (e.g. Safari in macOS 15.1) there is
        // a bug where, when multiple tracks play back while another
        // application but Safari has focus, on returning focus to Safari,
        // multiple/all previously played tracks start playing at the same
        // time. Investigation indicated that these playback requests come
        // from the system/browser itself and that there was/is no faulty
        // asynchronous routine in faircamp's code found that causes this. In
        // order to work around this unexplained problem, we're tagging
        // tracks with a flag (track.solicitedPlayback) right before we
        // explicitly play them (this flag is unset again with each pause
        // event) and generally cancel playback requests on tracks where the
        // flag is not set - these we know to originate from the
        // system/browser.
        track.solicitedPlayback = true;

        if (dockedPlayer.speedButton) {
            setSpeed(track);
        }

        setVolume(track);

        const started = track.audio.play();
        if (started) started.catch(error => playRejected(track, error));
    }

    if (track.seekTo === undefined) {
        playCallback();
    } else {
        seek(track, playCallback);
    }
}

// One of the following:
// - Request to play the active track
// - Request to cancel seeking/loading the active track
// - Request to pause the active track
// - Request to reset the active track and play another
function requestPlaybackChange(track) {
    if (track === activeTrack && track.reconnecting) {
        stopReconnecting(track);
        return;
    }

    if (track === activeTrack) {
        if (track.seeking) {
            track.seeking.cancel();
        } else if (track.audio.paused) {
            play(track);
        } else {
            track.pauseRequested = true;
            delete track.interrupted;
            track.audio.pause();
        }
    } else {
        const playNext = () => {
            setActive(track);
            play(track);
        };

        reset(activeTrack, playNext);
    }
}

// One of the following:
// - Request to make the active and playing track jump to another point
// - Request to play the active but paused track from a specific point
// - Request to make the active but currently seeking/loading track seek to another point
// - Request to reset the active track and play another from a specific point
function requestSeek(track, seekTo) {
    if (track === activeTrack) {
        if (track.seeking) {
            track.seekTo = seekTo;
        } else if (track.audio.paused) {
            track.seekTo = seekTo;
            play(track);
        } else /* track is playing */ {
            track.audio.currentTime = seekTo;
            updatePlayhead(track);
            announcePlayhead(track);
        }
    } else {
        const playNext = () => {
            setActive(track);
            track.seekTo = seekTo;
            play(track);
        };

        reset(activeTrack, playNext);
    }
}

// Completely resets the track to its original unintialized state. The given
// track can be in any possible state (seeking, playing, etc.), all is
// handled by this function.
function reset(track, onComplete = null) {
    const resetCallback = () => {
        // Remove emphasis in the track list
        track.container.classList.remove('active');

        if (track.open) {
            // Reset "playback heads" back to the beginning
            track.audio.currentTime = 0;
            updatePlayhead(track, true);
            announcePlayhead(track);
            track.open = false;
        }

        // Remove any seekTo state
        delete track.seekTo;

        if (onComplete !== null) {
            onComplete();
        }
    };

    // Another track is active, so we either abort its seeking (if applies) or
    // pause it (if necessary) and reset it. Then we start the new track.
    if (track.seeking) {
        track.seeking.cancel();
        resetCallback();
    } else if (track.audio.paused) {
        resetCallback();
    } else {
        // The pause event occurs with a delay, so we defer resetting the track
        // and starting the next one until just after the pause event fires.
        track.onPause = resetCallback;
        track.pauseRequested = true;
        delete track.interrupted;
        track.audio.pause();
    }
}

function seek(track, onComplete = null) {
    const seeking = { onComplete };

    let closestPerformedSeek = 0;

    function tryFinishSeeking() {
        let closestAvailableSeek = 0;
        const { seekable } = track.audio;
        for (let index = 0; index < seekable.length; index++) {
            if (seekable.start(index) <= track.seekTo) {
                if (seekable.end(index) >= track.seekTo) {
                    track.audio.currentTime = track.seekTo;

                    const { onComplete } = track.seeking;

                    delete track.seeking;
                    delete track.seekTo;
                    clearInterval(seekInterval);

                    if (onComplete !== null) {
                        onComplete();
                    }
                } else {
                    closestAvailableSeek = seekable.end(index);
                }
            } else {
                break;
            }
        }

        // If we can not yet seek to exactly the point we want to get to,
        // but we can get at least one second closer to that point, we do it.
        // (the idea being that this more likely triggers preloading of the
        // area that we need to seek to)
        if (track.seeking && closestAvailableSeek - closestPerformedSeek > 1) {
            track.audio.currentTime = closestAvailableSeek;
            closestPerformedSeek = closestAvailableSeek;
        }
    }

    const seekInterval = setInterval(tryFinishSeeking, 30);

    seeking.cancel = () => {
        clearInterval(seekInterval);
        clearTimeout(track.startWatch);
        delete track.seeking;
        dockedPlayer.playbackButton.replaceChildren(playIcon.cloneNode(true));
        track.container.classList.remove('active');
        track.playbackButtonIcon.replaceChildren(playIcon.cloneNode(true));
        listenButtonIcon.replaceChildren(playIcon.cloneNode(true));
        listenButtonLabel.textContent = idleListenLabel(track);
    };

    // We expose `cancel` and `onComplete` on the seeking object (and `seekTo`
    // on track itself) so that consecutive parallel playback/seek requests
    // may either cancel seeking (by calling `track.seeking.cancel()`) or
    // reconfigure up to which time seeking should occur (by setting
    // `track.seekTo = newSeekPoint`), or reconfigure what should happen
    // after seeking completes (by setting `track.onComplete = callback).
    track.seeking = seeking;
}

// Where a track would continue from if played now: a pending seek (a #t= address or a restored
// position) or wherever it was paused.
const RESUME_LABEL_MIN_POSITION = 5;
function idleListenLabel(track) {
    const position = track.seekTo ?? track.audio?.currentTime ?? 0;
    return position >= RESUME_LABEL_MIN_POSITION ? PLAYER_JS_T.resume : PLAYER_JS_T.listen;
}

function setActive(track) {
    activeTrack = track;

    // Emphasize active track in the track list.
    track.container.classList.add('active');

    if (dockedPlayer.speedButton) {
        // Enable or disable speed controls and reset speed for this track
        if (track.speedControls) {
            dockedPlayer.speedButton.disabled = false;
        } else {
            dockedPlayer.speedButton.disabled = true;

            if (speed !== 100) {
                speed = 100;
                dockedPlayer.speedMultiplier.textContent = (speed / 100).toFixed(1);
            }
        }
    }
}

function setSpeed(track) {
    // Our internal speed representation is in percent so we translate to a
    // multiplication factor here
    track.audio.playbackRate = speed / 100;
}

function setVolume(track) {
    if (volume.finegrained) {
        track.audio.muted = false;
        track.audio.volume = volume.level;
    } else {
        track.audio.muted = (volume.level === 0);
    }
}

function toggleMute() {
    if (volume.level > 0) {
        volume.restoreLevel = volume.level;
        volume.level = 0;
    } else if (volume.restoreLevel) {
        volume.level = volume.restoreLevel;
        delete volume.restoreLevel;
    } else {
        volume.level = 1;
    }
    updateVolume();
}

function updatePlayhead(track, reset = false) {
    const { audio } = track;
    const factor = reset ? 0 : audio.currentTime / track.duration;

    dockedPlayer.progress.style.setProperty('width', `${factor * 100}%`);
    dockedPlayer.currentTime.textContent = formatTime(audio.currentTime);
    dockedPlayer.timelineInput.value = audio.currentTime;

    if (track.waveform) {
        track.waveform.svg.querySelector('linearGradient.playback stop:nth-child(1)').setAttribute('offset', factor);
        track.waveform.svg.querySelector('linearGradient.playback stop:nth-child(2)').setAttribute('offset', factor + 0.0001);
        track.waveform.input.value = audio.currentTime;
    }
}

function updateSpeed() {
    dockedPlayer.speedMultiplier.textContent = (speed / 100).toFixed(1);
    setSpeed(activeTrack);
}

function updateVolume(persist = true) {
    // We may only unmute and make the track audible if its playback is
    // currently solicited by us (see other comments on solicitedPlaback).
    if (activeTrack && activeTrack.solicitedPlayback) {
        setVolume(activeTrack);
    }

    // Render volume button

    const RADIUS = 32;
    const degToRad = deg => (deg * Math.PI) / 180;

    // Compute a path's d attribute for a ring segment.
    // In clock terms we start at 12 o'clock and we go clockwise.
    const segmentD = (beginAngle, arcAngle) => {
        let largeArcFlag = arcAngle < 180 ? 0 : 1 ;

        let beginAngleRad = degToRad(beginAngle);
        let beginX = Math.sin(beginAngleRad);
        let beginY = -Math.cos(beginAngleRad);

        let endAngleRad = degToRad(beginAngle + arcAngle);
        let endX = Math.sin(endAngleRad);
        let endY = -Math.cos(endAngleRad);

        const outerRadius = RADIUS;
        let segmentOuterBeginX = RADIUS + beginX * outerRadius;
        let segmentOuterBeginY = RADIUS + beginY * outerRadius;

        let segmentOuterEndX = RADIUS + endX * outerRadius;
        let segmentOuterEndY = RADIUS + endY * outerRadius;

        let innerRadius = RADIUS * 0.8;
        let segmentInnerBeginX = RADIUS + beginX * innerRadius;
        let segmentInnerBeginY = RADIUS + beginY * innerRadius;

        let segmentInnerEndX = RADIUS + endX * innerRadius;
        let segmentInnerEndY = RADIUS + endY * innerRadius;

        return `
            M ${segmentOuterBeginX},${segmentOuterBeginY}
            A ${outerRadius} ${outerRadius} 0 ${largeArcFlag} 1 ${segmentOuterEndX},${segmentOuterEndY}
            L ${segmentInnerEndX},${segmentInnerEndY}
            A ${innerRadius} ${innerRadius} 0 ${largeArcFlag} 0 ${segmentInnerBeginX},${segmentInnerBeginY}
            Z
        `;
    };

    const displayedLevel = volume.finegrained ? volume.level : (volume.level > 0 ? 1 : 0);

    dockedPlayer.volume.knob.classList.toggle('muted', displayedLevel === 0);
    dockedPlayer.volume.knobSvgTitle.textContent = displayedLevel > 0 ? PLAYER_JS_T.mute : PLAYER_JS_T.unmute;

    const beginAngle = -135;
    const arcAngle = displayedLevel * 270;

    const knobAngle = beginAngle + arcAngle;
    dockedPlayer.volume.knob.querySelector('path.knob').setAttribute('transform', `rotate(${knobAngle} 32 32)`);

    const activeD = displayedLevel > 0 ? segmentD(beginAngle, arcAngle) : '';
    dockedPlayer.volume.knob.querySelector('path.active_range').setAttribute('d', activeD);

    const inactiveD = displayedLevel < 1 ? segmentD(beginAngle + arcAngle, 270 - arcAngle) : '';
    dockedPlayer.volume.knob.querySelector('path.inactive_range').setAttribute('d', inactiveD);

    const percent = displayedLevel * 100;
    const percentFormatted = percent % 1 > 0.1 ? (Math.trunc(percent * 10) / 10) : Math.trunc(percent);
    dockedPlayer.volume.sliderInput.setAttribute('aria-valuetext', `${PLAYER_JS_T.volume} ${percentFormatted}%`);
    dockedPlayer.volume.sliderInput.value = displayedLevel;

    // Render volume slider

    // TODO: Pre-store the two querySelector results (also elsewhere)
    dockedPlayer.volume.slider.querySelector('linearGradient#gradient_level stop:nth-child(1)').setAttribute('offset', displayedLevel);
    dockedPlayer.volume.slider.querySelector('linearGradient#gradient_level stop:nth-child(2)').setAttribute('offset', displayedLevel + 0.0001);

    // These are be re-applied from the respective mousemove handler if
    // needed, until then they are removed to avoid potential visual state
    // indication conflicts (as were observed).
    dockedPlayer.volume.slider.classList.remove('decrease', 'increase');

    if (persist) {
        localStorage.setItem('faircampVolume', volume.level.toString());
    }
}

dockedPlayer.container.addEventListener('keydown', event => {
    if (modifierPressed(event)) return;

    if (event.key === 'ArrowLeft') {
        event.preventDefault();
        const seekTo = Math.max(0, activeTrack.audio.currentTime - 5);
        requestSeek(activeTrack, seekTo);
    } else if (event.key === 'ArrowRight') {
        event.preventDefault();
        const seekTo = Math.min(activeTrack.duration - 1, activeTrack.audio.currentTime + 5);
        requestSeek(activeTrack, seekTo);
    }
});

dockedPlayer.playbackButton.addEventListener('click', () => {
    requestPlaybackChange(activeTrack);
});

// Not available on a track player
if (dockedPlayer.nextTrackButton) {
    dockedPlayer.nextTrackButton.addEventListener('click', () => {
        if (activeTrack.nextStreamableTrack) {
            requestPlaybackChange(activeTrack.nextStreamableTrack);
        }
    });
}

// Only available when enabled
if (dockedPlayer.speedButton) {
    dockedPlayer.speedButton.addEventListener('auxclick', event => {
        event.preventDefault();

        if (activeTrack.speedControls) {
            speed = 100;
            updateSpeed();
        }
    });

    dockedPlayer.speedButton.addEventListener('click', () => {
        if (activeTrack.speedControls) {
            if (speed < 100) {
                speed = 100;
            } else if (speed < 120) {
                speed = 120;
            } else if (speed < 140) {
                speed = 140;
            } else if (speed < 160) {
                speed = 160;
            } else if (speed < 180) {
                speed = 180;
            } else if (speed < 200) {
                speed = 200;
            } else {
                speed = 100;
            }

            updateSpeed();
        }
    });

    // Prevent context menu from opening when using right-click to reset
    // playback speed.
    dockedPlayer.speedButton.addEventListener('contextmenu', event => event.preventDefault());

    dockedPlayer.speedButton.addEventListener('keydown', event => {
        if (modifierPressed(event)) return;

        if (activeTrack.speedControls) {
            if (event.key === 'ArrowDown' && speed > 30) {
                speed -= 10;
            } else if (event.key === 'ArrowUp' && speed < 300) {
                speed += 10;
            } else {
                return;
            }

            updateSpeed();
        }

        event.preventDefault();
        event.stopPropagation();
    });

    dockedPlayer.speedButton.addEventListener('wheel', event => {
        if (activeTrack.speedControls) {
            if (event.deltaY < 0 && speed < 300) {
                speed += 10;
            } else if (event.deltaY > 0 && speed > 30) {
                speed -= 10;
            }

            updateSpeed();
        }

        event.preventDefault();
    });
}

dockedPlayer.timeline.addEventListener('click', () => {
    const factor = (event.clientX - dockedPlayer.timeline.getBoundingClientRect().x) / dockedPlayer.timeline.getBoundingClientRect().width;
    const seekTo = factor * dockedPlayer.timelineInput.max;
    requestSeek(activeTrack, seekTo);
    dockedPlayer.timeline.classList.add('focus_from_click');
    dockedPlayer.timelineInput.focus();
});

dockedPlayer.timelineInput.addEventListener('blur', () => {
    dockedPlayer.timeline.classList.remove('focus', 'focus_from_click');
});

dockedPlayer.timelineInput.addEventListener('focus', () => {
    dockedPlayer.timeline.classList.add('focus');
});

dockedPlayer.timelineInput.addEventListener('keydown', event => {
    if (modifierPressed(event)) return;

    if (event.key === ' ' || event.key === 'Enter') {
        event.preventDefault();
        requestPlaybackChange(activeTrack);
    }
});

dockedPlayer.volume.container.addEventListener('auxclick', event => {
    event.preventDefault();
    volume.level = volume.level < 1 ? 1 : 0;
    updateVolume();
});

// Prevent context menu from opening when using right-click to reset volume.
dockedPlayer.volume.container.addEventListener('contextmenu', event => event.preventDefault());

dockedPlayer.volume.container.addEventListener('mouseenter', () => {
    // On Chromium we observed that in mobile device simulation, touch events
    // on entirely unrelated elements (e.g. the global "Listen" button) could
    // trigger mouseenter/mouseleave events on the volume container.
    // Therefore we make sure not to process these events when there is no
    // hover capability.
    if (hoverAvailable()) {
        dockedPlayer.volume.container.classList.add('hover');
    }
});

dockedPlayer.volume.container.addEventListener('mouseleave', () => {
    // See note for mouseenter
    if (hoverAvailable()) {
        dockedPlayer.volume.container.classList.remove('hover');
        dockedPlayer.volume.slider.classList.remove('decrease', 'increase');
    }
});

dockedPlayer.volume.container.addEventListener('wheel', event => {
    event.preventDefault();

    if (volume.finegrained) {
        volume.level += event.deltaY * -0.0001;

        if (volume.level > 1) {
            volume.level = 1;
        } else if (volume.level < 0) {
            volume.level = 0;
        }
    } else {
        if (event.deltaY < 0) {
            volume.level = 1;
        } else if (event.deltaY > 0) {
            volume.level = 0;
        }
    }

    updateVolume();
});

dockedPlayer.volume.knob.addEventListener('click', () => {
    if (hoverAvailable() || !volume.finegrained) {
        toggleMute();
    } else {
        // On mobiles/tablets with finegrained volume but without hover
        // capability, hover (for revealing the volume slider) is emulated by
        // clicking the volume knob.
        dockedPlayer.volume.container.classList.toggle('hover');
    }
});

dockedPlayer.volume.knob.addEventListener('keydown', event => {
    if (modifierPressed(event)) return;

    if (event.key === 'ArrowDown') {
        volume.level -= 0.02;
    } else if (event.key === 'ArrowUp') {
        volume.level += 0.02;
    } else {
        return;
    }

    if (volume.level > 1) {
        volume.level = 1;
    } else if (volume.level < 0) {
        volume.level = 0;
    }

    updateVolume();

    event.preventDefault();
    event.stopPropagation();
});

dockedPlayer.volume.slider.addEventListener('mousedown', event => {
    if (event.button === 0 /* === primary button */) {
        const clickAndDragHandler = event => {
            const svgRect = dockedPlayer.volume.sliderSvg.getBoundingClientRect()
            const clampedMouseX = Math.min(Math.max(0, event.clientX - svgRect.x), svgRect.width);
            volume.level = clampedMouseX / svgRect.width;
            updateVolume();
        };

        clickAndDragHandler(event);

        window.addEventListener('mousemove', clickAndDragHandler);
        dockedPlayer.volume.slider.classList.add('dragging');

        window.addEventListener('mouseup', () => {
            window.removeEventListener('mousemove', clickAndDragHandler);
            dockedPlayer.volume.slider.classList.remove('dragging');
        }, { once: true });
    }
});

dockedPlayer.volume.slider.addEventListener('mousemove', event => {
    const svgRect = dockedPlayer.volume.sliderSvg.getBoundingClientRect()
    const clampedMouseX = Math.min(Math.max(0, event.clientX - svgRect.x), svgRect.width);
    const mouseLevel = clampedMouseX / svgRect.width;

    if (mouseLevel > volume.level) {
        dockedPlayer.volume.slider.classList.remove('decrease');
        dockedPlayer.volume.slider.classList.add('increase');
        dockedPlayer.volume.slider.querySelector('linearGradient#gradient_level_increase stop:nth-child(1)').setAttribute('offset', mouseLevel);
        dockedPlayer.volume.slider.querySelector('linearGradient#gradient_level_increase stop:nth-child(2)').setAttribute('offset', mouseLevel + 0.0001);
    } else {
        dockedPlayer.volume.slider.classList.remove('increase');
        dockedPlayer.volume.slider.classList.add('decrease');
        dockedPlayer.volume.slider.querySelector('linearGradient#gradient_level_decrease stop:nth-child(1)').setAttribute('offset', mouseLevel);
        dockedPlayer.volume.slider.querySelector('linearGradient#gradient_level_decrease stop:nth-child(2)').setAttribute('offset', mouseLevel + 0.0001);
    }

});

const handleTouch = event => {
    for (const touch of event.changedTouches) {
        const svgRect = dockedPlayer.volume.sliderSvg.getBoundingClientRect()
        const clampedTouchX = Math.min(Math.max(0, touch.clientX - svgRect.x), svgRect.width);
        volume.level = clampedTouchX / svgRect.width;
        updateVolume();
    }
};

dockedPlayer.volume.slider.addEventListener('touchcancel', handleTouch);
dockedPlayer.volume.slider.addEventListener('touchend', handleTouch);
dockedPlayer.volume.slider.addEventListener('touchmove', handleTouch);
dockedPlayer.volume.slider.addEventListener('touchstart', handleTouch);

dockedPlayer.volume.sliderInput.addEventListener('blur', () => {
    dockedPlayer.volume.slider.classList.remove('focus');
});

dockedPlayer.volume.sliderInput.addEventListener('focus', () => {
    dockedPlayer.volume.slider.classList.add('focus');
});

dockedPlayer.volume.sliderInput.addEventListener('input', () => {
    volume.level = parseFloat(dockedPlayer.volume.sliderInput.valueAsNumber);
    updateVolume();
});

// This was observed to jump between 0 and 1 without a single step in between,
// hence we disable the default behavior and handle it ourselves
dockedPlayer.volume.sliderInput.addEventListener('keydown', event => {
    if (modifierPressed(event)) return;

    if (event.key === 'ArrowLeft' || event.key === 'ArrowDown') {
        volume.level -= 0.02;
    } else if (event.key === 'ArrowRight' || event.key === 'ArrowUp') {
        volume.level += 0.02;
    } else if (event.key === 'Enter' || event.key === ' ') {
        toggleMute();
    } else {
        return;
    }

    if (volume.level > 1) {
        volume.level = 1;
    } else if (volume.level < 0) {
        volume.level = 0;
    }

    updateVolume();

    event.preventDefault();
    event.stopPropagation();
});

// This was observed to "scroll" between 0 and 1 without a single step in between,
// hence we disable the default behavior and let the event bubble up to our own handler
dockedPlayer.volume.sliderInput.addEventListener('wheel', event => event.preventDefault());

if (listenButton) {
    listenButton.addEventListener('click', () => {
        requestPlaybackChange(activeTrack);
    });
}

if (navigator.mediaSession) {
    navigator.mediaSession.setActionHandler('play', () => {
        requestPlaybackChange(activeTrack);
    });

    navigator.mediaSession.setActionHandler('pause', () => {
        requestPlaybackChange(activeTrack);
    });

    const jumpTo = seconds => {
        const track = activeTrack;
        if (!track || !track.audio) return;
        const to = Math.max(0, Math.min(track.duration, seconds));
        if (track.seeking) {
            track.seekTo = to;
        } else {
            track.audio.currentTime = to;
            updatePlayhead(track);
        }
    };

    const handlers = {
        seekbackward: details => jumpTo(activeTrack.audio.currentTime - (details.seekOffset ?? 10)),
        seekforward: details => jumpTo(activeTrack.audio.currentTime + (details.seekOffset ?? 30)),
        seekto: details => jumpTo(details.seekTime)
    };

    for (const [action, handler] of Object.entries(handlers)) {
        try { navigator.mediaSession.setActionHandler(action, handler); } catch {}
    }
}

// What the lock screen, the notification and a headset's display show.
function updateMediaSession(track) {
    if (!navigator.mediaSession || typeof MediaMetadata === 'undefined') return;
    const cover = document.querySelector('img[src*="release_"]');
    try {
        navigator.mediaSession.metadata = new MediaMetadata({
            title: track.title.textContent.trim(),
            artist: track.artists ? track.artists.textContent.trim() : '',
            artwork: cover ? [{ src: cover.currentSrc || cover.src }] : []
        });
    } catch {}
}

let lastPositionState = 0;
function updateMediaSessionPosition(track) {
    if (!navigator.mediaSession || !navigator.mediaSession.setPositionState || Date.now() - lastPositionState < 1000) return;
    lastPositionState = Date.now();
    try {
        navigator.mediaSession.setPositionState({ duration: track.duration, position: Math.min(track.audio.currentTime, track.duration), playbackRate: track.audio.playbackRate || 1 });
    } catch {}
}

const resizeObserver = new ResizeObserver(entries => {
    const minWidth = entries.reduce(
        (minWidth, entry) => Math.min(entry.contentRect.width, minWidth),
        Infinity
    );

    waveforms(minWidth);
});

let previousStreamableTrack = null;
let trackIndex = 0;
for (const container of document.querySelectorAll('.track')) {
    const artists = container.querySelector('.artists');
    const number = container.querySelector('.number');
    const title = container.querySelector('.title');

    const duration = parseFloat(container.dataset.duration);

    const track = {
        artists,
        container,
        duration,
        number,
        title
    };

    const audio = container.querySelector('audio');

    if (audio) {
        track.audio = audio;
        track.playbackButton = container.querySelector('.track_playback');
        track.playbackButtonIcon = container.querySelector('.track_playback .icon');
        track.speedControls = container.hasAttribute('data-speed-controls');

        // We only unmute tracks right before they play, muting them again at any
        // pause event. We do this because a bug in browsers on apple systems can
        // trigger sporadic, unsolicited playback of tracks in certain conditions
        // (see comment elsewhere on track.solicitedPlayback), and although we
        // cancel this unsolicited playback right away, it would be sometimes
        // audible for a brief moment (if we didn't keep tracks muted).
        audio.muted = true;

        // Playback buttons start off with tabindex="-1" because if the visitor
        // has JavaScript disabled the element should not be interacted with at
        // all. When JavaScript is available we revert to making the button
        // reachable by keyboard.
        track.playbackButton.tabIndex = 0;

        if (previousStreamableTrack !== null) {
            previousStreamableTrack.nextStreamableTrack = track;
        }

        previousStreamableTrack = track;

        audio.addEventListener('ended', event => {
            if (fallBackToNextSource(track)) { return; }

            if (track.nextStreamableTrack) {
                requestPlaybackChange(track.nextStreamableTrack);
            } else {
                reset(track);
                // Hide docked player
                document.body.classList.remove('player_active');
                dockedPlayer.status.setAttribute('aria-label', PLAYER_JS_T.playerClosed);

                const firstStreamableTrack = tracks.find(track => track.audio);
                setActive(firstStreamableTrack);
            }
        });

        audio.addEventListener('pause', event => {
            if (!track.solicitedPlayback || track.reconnecting) { return; }

            const requested = track.pauseRequested;
            delete track.pauseRequested;
            if (!requested && !audio.ended) { noteInterruption(track); }

            delete track.solicitedPlayback;
            track.audio.muted = true;

            clearInterval(globalUpdatePlayHeadInterval);

            container.classList.remove('playing');
            dockedPlayer.playbackButton.replaceChildren(playIcon.cloneNode(true));
            listenButtonIcon.replaceChildren(playIcon.cloneNode(true));
            listenButtonLabel.textContent = idleListenLabel(track);
            track.playbackButtonIcon.replaceChildren(playIcon.cloneNode(true));

            if (track.onPause) {
                track.onPause();
                delete track.onPause;
            } else {
                updatePlayhead(track);
                announcePlayhead(track);
            }
        });

        audio.addEventListener('play', event => {
            if (!track.solicitedPlayback) {
                // Unsolicited playback triggered by Apple/Safari (see comment
                // elsewhere regarding track.solicitedPlayback), we cancel it
                // immediately.
                audio.pause();
                return;
            }

            container.classList.add('playing');
            dockedPlayer.playbackButton.replaceChildren(pauseIcon.cloneNode(true));
            listenButtonIcon.replaceChildren(pauseIcon.cloneNode(true));
            listenButtonLabel.textContent = PLAYER_JS_T.pause;
            track.playbackButtonIcon.replaceChildren(pauseIcon.cloneNode(true));

            globalUpdatePlayHeadInterval = setInterval(() => { if (!document.hidden) updatePlayhead(track); }, PLAYHEAD_REDRAW_MS);
            updatePlayhead(track);
            announcePlayhead(track);
        });

        audio.addEventListener('playing', event => {
            if (!track.solicitedPlayback) { return; }

            dockedPlayer.playbackButton.replaceChildren(pauseIcon.cloneNode(true));
            listenButtonIcon.replaceChildren(pauseIcon.cloneNode(true));
            listenButtonLabel.textContent = PLAYER_JS_T.pause;
            track.playbackButtonIcon.replaceChildren(pauseIcon.cloneNode(true));
        });

        audio.addEventListener('waiting', event => {
            if (!track.solicitedPlayback) { return; }

            // TODO: Eventually we could augment various screenreader labels here to
            //       indicate the loading state too
            dockedPlayer.playbackButton.replaceChildren(loadingIcon.cloneNode(true));
            listenButtonIcon.replaceChildren(loadingIcon.cloneNode(true));
            listenButtonLabel.textContent = PLAYER_JS_T.pause;
            track.playbackButtonIcon.replaceChildren(loadingIcon.cloneNode(true));
        });

        track.playbackButton.addEventListener('click', event => {
            event.preventDefault();
            requestPlaybackChange(track);
        });

        container.addEventListener('keydown', event => {
            if (modifierPressed(event)) return;

            if (event.key === 'ArrowLeft') {
                event.preventDefault();
                const seekTo = Math.max(0, track.audio.currentTime - 5);
                requestSeek(track, seekTo);
            } else if (event.key === 'ArrowRight') {
                event.preventDefault();
                const seekTo = Math.min(track.duration - 1, track.audio.currentTime + 5);
                requestSeek(track, seekTo);
            }
        });
    }

    const waveformContainer = container.querySelector('.waveform');

    if (waveformContainer) {
        const input = waveformContainer.querySelector('.waveform input');
        const svg = waveformContainer.querySelector('.waveform svg');

        const peaks = decode(svg.dataset.peaks).map(peak => peak / 63);

        track.waveform = {
            container: waveformContainer,
            input,
            peaks,
            svg
        };

        if (audio) {
            track.waveform.container.addEventListener('click', event => {
                const factor = (event.clientX - track.waveform.input.getBoundingClientRect().x) / track.waveform.input.getBoundingClientRect().width;
                const seekTo = factor * track.waveform.input.max
                requestSeek(track, seekTo);
                track.waveform.input.classList.add('focus_from_click');
                track.waveform.input.focus();
            });

            track.waveform.container.addEventListener('mouseenter', event => {
                track.waveform.container.classList.add('seek');
            });

            track.waveform.container.addEventListener('mousemove', event => {
                const factor = (event.clientX - track.waveform.container.getBoundingClientRect().x) / track.waveform.container.getBoundingClientRect().width;
                // TODO: Pre-store the two querySelector results
                track.waveform.svg.querySelector('linearGradient.seek stop:nth-child(1)').setAttribute('offset', factor);
                track.waveform.svg.querySelector('linearGradient.seek stop:nth-child(2)').setAttribute('offset', factor + 0.0001);
            });

            track.waveform.container.addEventListener('mouseout', event => {
                track.waveform.container.classList.remove('seek');
            });

            track.waveform.input.addEventListener('blur', () => {
                track.waveform.input.classList.remove('focus_from_click');
            });

            track.waveform.input.addEventListener('focus', () => {
                announcePlayhead(track);
            });

            track.waveform.input.addEventListener('keydown', event => {
                if (modifierPressed(event)) return;

                if (event.key === ' ' || event.key === 'Enter') {
                    event.preventDefault();
                    requestPlaybackChange(track);
                }
            });
        }

        // Initialize playback/seek gradients
        const SVG_XMLNS = 'http://www.w3.org/2000/svg';

        svg.setAttribute('xmlns', SVG_XMLNS);
        svg.setAttribute('height', `${TRACK_HEIGHT_EM}em`);

        const defs = document.createElementNS(SVG_XMLNS, 'defs');

        const playbackGradient = document.createElementNS(SVG_XMLNS, 'linearGradient');
        playbackGradient.classList.add('playback');
        playbackGradient.id = `gradient_playback_${trackIndex}`;
        const playbackGradientStop1 = document.createElementNS(SVG_XMLNS, 'stop');
        playbackGradientStop1.setAttribute('offset', '0');
        playbackGradientStop1.setAttribute('stop-color', 'var(--f1)');
        const playbackGradientStop2 = document.createElementNS(SVG_XMLNS, 'stop');
        playbackGradientStop2.setAttribute('offset', '0.000001');
        playbackGradientStop2.setAttribute('stop-color', 'hsla(0, 0%, 0%, 0)');
        playbackGradient.append(playbackGradientStop1, playbackGradientStop2);

        const seekGradient = document.createElementNS(SVG_XMLNS, 'linearGradient');
        seekGradient.classList.add('seek');
        seekGradient.id = `gradient_seek_${trackIndex}`;
        const seekGradientStop1 = document.createElementNS(SVG_XMLNS, 'stop');
        seekGradientStop1.setAttribute('offset', '0');
        seekGradientStop1.setAttribute('stop-color', 'var(--f3)');
        const seekGradientStop2 = document.createElementNS(SVG_XMLNS, 'stop');
        seekGradientStop2.setAttribute('offset', '0.000001');
        seekGradientStop2.setAttribute('stop-color', 'hsla(0, 0%, 0%, 0)');
        seekGradient.append(seekGradientStop1, seekGradientStop2);

        defs.append(playbackGradient);
        defs.append(seekGradient);
        svg.prepend(defs);

        svg.querySelector('path.playback').setAttribute('stroke', `url(#gradient_playback_${trackIndex})`);
        svg.querySelector('path.seek').setAttribute('stroke', `url(#gradient_seek_${trackIndex})`);

        // Trigger waveform recomputation on resize (this also triggers the
        // first draw after the initial page load).
        const waveformParent = track.waveform.container.parentElement;
        resizeObserver.observe(waveformParent);
    }

    trackIndex++;
    tracks.push(track);
}

window.addEventListener('hashchange', event => {
    const params = parseHashParams();

    if (params) {
        requestSeek(params.track, params.time ?? 0);
        params.track.playbackButton.focus();
        // TODO: This can be observed as a brief flicker in the address bar
        // (when you look for it). Possibly look for a more elegant way in
        // the future.
        history.replaceState(null, '', ' ');
        event.preventDefault();
    }
});

window.addEventListener('keydown', event => {
    if (modifierPressed(event)) return;

    if (event.key === 'm') {
        const { target } = event;

        // TODO: Stop propagation at source instead (event.stopPropagation())?
        if (target.tagName !== 'INPUT' || (target.type !== 'search' && target.type !== 'text')) {
            toggleMute();
            event.preventDefault();
        }
    }
});

// Resume playback (fairmixes): a long mix remembers where the visitor stopped, so leaving the
// page does not mean starting a ten-minute-plus mix over. One entry per page, for the track last
// played; restoring it reuses the paused-at-seekTo state that a #t= address already produces.
const RESUME_MIN_DURATION = 600;
const RESUME_MIN_POSITION = 5;
const RESUME_END_MARGIN = 10;
const RESUME_SAVE_INTERVAL_MS = 5000;
const resumeKey = `faircampResume:${location.pathname}`;
let lastResumeSave = 0;

function readResume() {
    try {
        return JSON.parse(localStorage.getItem(resumeKey));
    } catch {
        return null;
    }
}

// localStorage throws when it is blocked or full; losing a position must not break playback.
function writeResume(value) {
    try {
        if (value === null) {
            localStorage.removeItem(resumeKey);
        } else {
            localStorage.setItem(resumeKey, JSON.stringify(value));
        }
    } catch {}
}

function saveResume(track, force) {
    if (track.duration < RESUME_MIN_DURATION) return;

    // While a seek is pending (including a restored position that was not played yet),
    // currentTime is not where the visitor is.
    if (track.seeking || track.seekTo !== undefined) return;

    const now = Date.now();
    if (!force && now - lastResumeSave < RESUME_SAVE_INTERVAL_MS) return;
    lastResumeSave = now;

    const position = track.audio.currentTime;

    // At the very start or the very end there is nothing to resume, and an older entry
    // must not outlive a restart or a finished mix.
    if (position < RESUME_MIN_POSITION || position > track.duration - RESUME_END_MARGIN) {
        writeResume(null);
    } else {
        writeResume({ track: tracks.indexOf(track), position, duration: track.duration });
    }
}

function savedResume() {
    const saved = readResume();
    const track = saved && tracks[saved.track];

    if (!track || !track.audio || track.duration < RESUME_MIN_DURATION) return null;

    // A different mix under the same address (replaced, re-edited) must not resume at an
    // unrelated point.
    if (!(Math.abs(saved.duration - track.duration) <= 1)) return null;

    if (!(saved.position >= RESUME_MIN_POSITION && saved.position <= track.duration - RESUME_END_MARGIN)) return null;

    return { position: saved.position, track };
}

for (const track of tracks) {
    if (!track.audio) continue;

    track.audio.addEventListener('timeupdate', () => saveResume(track, false));
    track.audio.addEventListener('pause', () => saveResume(track, true));
}

// A paused track was saved by its pause event, and one that has not been played since the
// position was restored must not overwrite it with 0.
function saveActiveTrack() {
    if (activeTrack && activeTrack.audio && !activeTrack.audio.paused) {
        saveResume(activeTrack, true);
    }
}

window.addEventListener('pagehide', saveActiveTrack);
document.addEventListener('visibilitychange', () => {
    if (document.visibilityState === 'hidden') saveActiveTrack();
});

// Reconnecting: when the server goes away (a pod restart, a dropped connection) and the audio
// already buffered runs out, some browsers give up on the audio element for good, even though the
// page still looks like it is playing. So a track that was playing and whose playhead has not
// moved is reloaded at the position it stopped at, again and again with growing pauses, until
// the audio flows. A browser that has not reported an error gets a long time first, because a
// slow connection is not a lost one.
const STALL_ERROR_MS = 2000;
const STALL_SILENT_MS = 15000;
const RECONNECT_DELAYS_MS = [1000, 2000, 4000, 8000, 15000, 30000];

function showReconnecting(track) {
    track.playbackButtonIcon.replaceChildren(loadingIcon.cloneNode(true));
    dockedPlayer.playbackButton.replaceChildren(loadingIcon.cloneNode(true));
    listenButtonIcon.replaceChildren(loadingIcon.cloneNode(true));
    listenButtonLabel.textContent = PLAYER_JS_T.reconnecting;
}

function attemptReconnect(track) {
    const state = track.reconnecting;
    if (!state) return;

    if (track.seeking) track.seeking.cancel();
    track.audio.load();
    track.seekTo = state.position;
    play(track);
    showReconnecting(track);

    const delay = RECONNECT_DELAYS_MS[Math.min(state.attempt, RECONNECT_DELAYS_MS.length - 1)];
    state.attempt++;
    state.timer = setTimeout(() => attemptReconnect(track), delay);
}

function startReconnecting(track) {
    track.reconnecting = { position: track.audio.currentTime, attempt: 0 };
    attemptReconnect(track);
}

// A visitor who presses the button while it says "reconnecting" means "stop".
function stopReconnecting(track) {
    clearTimeout(track.reconnecting.timer);
    delete track.reconnecting;
    if (track.seeking) track.seeking.cancel();
    delete track.solicitedPlayback;
    listenButtonLabel.textContent = idleListenLabel(track);
}

for (const track of tracks) {
    if (!track.audio) continue;

    // Some browsers say so at once (and then pause); others just stop, which the watchdog catches.
    track.audio.addEventListener('error', () => {
        if (track.solicitedPlayback && !track.reconnecting) {
            sendListenInfo(track, 'reconnect:error');
            startReconnecting(track);
        }
    });

    track.audio.addEventListener('playing', () => {
        if (track.reconnecting && !track.seeking) {
            clearTimeout(track.reconnecting.timer);
            delete track.reconnecting;
        }
    });
}

setInterval(() => {
    const track = activeTrack;
    if (!track || !track.audio || track.reconnecting || track.seeking) return;

    const { audio } = track;
    if (!track.solicitedPlayback || audio.paused || audio.ended) {
        track.lastMoved = Date.now();
        return;
    }

    if (audio.currentTime !== track.lastTime) {
        track.lastTime = audio.currentTime;
        track.lastMoved = Date.now();
    } else if (Date.now() - track.lastMoved >= (audio.error ? STALL_ERROR_MS : STALL_SILENT_MS)) {
        sendListenInfo(track, `watchdog:${Date.now() - track.lastMoved}ms`);
        startReconnecting(track);
    }
}, 1000);

// Listen tracking (fairmixes/docs/LISTEN-TRACKING.md): what the player does is reported to a path
// on this same site, which the web server counts from its log. The session id is made up for this
// page load and kept in memory only: no cookie, nothing stored, nothing to link two visits. A
// failed report is nobody's problem, so none of this can get in the way of playback.
const LISTEN_BEAT_MS = 30000;
const listenSession = Array.from(crypto.getRandomValues(new Uint8Array(12)), byte => (byte % 36).toString(36)).join('');

// Without a network (a downloaded mix on a plane) events wait in localStorage, and are sent with
// their age when the network is back. This is the only time anything of this is stored.
const LISTEN_QUEUE_KEY = 'fairmixesListenQueue';
const LISTEN_QUEUE_MAX = 400;
const LISTEN_QUEUE_SPACING_MS = 600;

function sendListenEvent(event, track, extra = '') {
    try {
        const page = encodeURI(location.pathname).replace(/&/g, '%26');
        const query = `e=${event}&s=${listenSession}&t=${tracks.indexOf(track)}&p=${Math.round(track.audio.currentTime)}&d=${Math.round(track.duration)}&u=${page}${DEBUG ? `&tid=${traceId}` : ''}${extra}`;

        if (navigator.onLine === false) {
            const queue = JSON.parse(localStorage.getItem(LISTEN_QUEUE_KEY) ?? '[]');
            queue.push([Date.now(), query]);
            localStorage.setItem(LISTEN_QUEUE_KEY, JSON.stringify(queue.slice(-LISTEN_QUEUE_MAX)));
        } else {
            navigator.sendBeacon(`/_l?${query}`);
        }
    } catch {}
}

// Once per reason and track and page load: a reconnect loop must not flood the log. The detail is
// readyState, networkState, whether a service worker controls the page, whether a seek was pending
// (a resume or #t= address) and the media error code.
const reportedFailures = new Map();

function sendListenFailure(track, reason) {
    const key = `${tracks.indexOf(track)}:${reason}`;
    const seen = reportedFailures.get(key) ?? 0;
    if (seen >= (reason === 'gave-up' ? 8 : 1)) return;
    reportedFailures.set(key, seen + 1);

    sendListenEvent('fail', track, `&r=${reason}&x=${audioState(track)}${DEBUG ? `&tl=${timeline.join(',').slice(-1500)}` : ''}`);
}

function audioState(track) {
    const { audio } = track;
    return `rs${audio.readyState}.ns${audio.networkState}.sw${navigator.serviceWorker && navigator.serviceWorker.controller ? 1 : 0}.sk${track.seeking ? 1 : 0}.ec${audio.error ? audio.error.code : 0}`;
}

// Things worth knowing that are not failures: an interruption, a resume, the watchdog stepping in.
function sendListenInfo(track, reason) {
    sendListenEvent('info', track, `&r=${reason}&x=${audioState(track)}`);
}

function sendQueuedListenEvents() {
    try {
        const queue = JSON.parse(localStorage.getItem(LISTEN_QUEUE_KEY) ?? '[]');
        localStorage.removeItem(LISTEN_QUEUE_KEY);

        // Paced, because the server limits how fast one client may report.
        queue.forEach(([at, query], index) => setTimeout(() => {
            try {
                navigator.sendBeacon(`/_l?${query}&a=${Math.round((Date.now() - at) / 1000)}`);
            } catch {}
        }, index * LISTEN_QUEUE_SPACING_MS));
    } catch {}
}

window.addEventListener('online', sendQueuedListenEvents);
if (navigator.onLine !== false) sendQueuedListenEvents();

function endListen(track) {
    if (!track.listening) return;
    track.listening = false;
    sendListenEvent('stop', track);
}

for (const track of tracks) {
    if (!track.audio) continue;

    for (const name of ['loadstart', 'durationchange', 'loadedmetadata', 'loadeddata', 'canplay', 'canplaythrough', 'playing', 'waiting', 'stalled', 'suspend', 'abort', 'emptied', 'pause', 'seeking', 'seeked', 'ended']) {
        track.audio.addEventListener(name, () => mark(track, name));
    }
    // A failing <source> reports on itself and does not bubble, so this one listens while capturing.
    track.audio.addEventListener('error', event => mark(track, event.target === track.audio ? 'error' : 'sourceerror'), true);

    track.audio.addEventListener('play', () => { if (track.solicitedPlayback) updateMediaSession(track); });
    track.audio.addEventListener('timeupdate', () => { if (track === activeTrack) updateMediaSessionPosition(track); });
    for (const [name, state] of [['playing', 'playing'], ['pause', 'paused'], ['ended', 'none']]) {
        track.audio.addEventListener(name, () => {
            if (navigator.mediaSession && track === activeTrack) navigator.mediaSession.playbackState = state;
        });
    }

    track.waits = { count: 0, ms: 0 };
    track.audio.addEventListener('waiting', () => {
        if (track.listening && !track.audio.seeking && track.waitStart === undefined) track.waitStart = performance.now();
    });
    for (const name of ['playing', 'pause', 'seeked', 'ended']) {
        track.audio.addEventListener(name, () => {
            if (track.waitStart === undefined) return;
            track.waits.count++;
            track.waits.ms += Math.round(performance.now() - track.waitStart);
            delete track.waitStart;
        });
    }

    track.audio.addEventListener('playing', () => {
        if (track.resuming) {
            delete track.resuming;
            delete track.interrupted;
            sendListenInfo(track, 'resumed');
        }
    });

    track.audio.addEventListener('playing', () => {
        clearTimeout(track.startWatch);
        if (!track.solicitedPlayback || track.listening) return;
        track.listening = true;
        track.playingAt = performance.now();
        track.playedFrom = track.audio.currentTime;
        sendListenEvent('play', track);

        // Some phones say "playing" and then never move. A start after a seek can be slow, so it
        // has to still be stuck a while later, and a seek in the meantime makes the check moot.
        const from = track.audio.currentTime;
        let sought = false;
        track.audio.addEventListener('seeking', () => sought = true, { once: true });
        const stuck = () => !sought && track.listening && !track.audio.paused && track.audio.currentTime < from + STALLED_ADVANCE_S;
        clearTimeout(track.stallWatch);
        track.stallWatch = setTimeout(() => {
            if (!stuck()) return;
            track.stallWatch = setTimeout(() => {
                if (stuck()) sendListenFailure(track, 'stalled');
            }, STALLED_CONFIRM_MS);
        }, STALLED_CHECK_MS);
    });

    // A pause while reconnecting is the browser giving up on a lost connection, not the visitor.
    track.audio.addEventListener('pause', () => {
        if (track.reconnecting) return;
        clearTimeout(track.startWatch);
        if (track.listening && performance.now() - track.playingAt < 3000 && track.audio.currentTime < track.playedFrom + 1) {
            sendListenFailure(track, 'gave-up');
        }
        endListen(track);
    });
    track.audio.addEventListener('error', () => {
        sendListenFailure(track, `error:${track.audio.error ? track.audio.error.code : 0}`);
    });
    track.audio.addEventListener('ended', () => endListen(track));
}

setInterval(() => {
    for (const track of tracks) {
        if (track.listening && !track.audio.paused) {
            sendListenEvent('beat', track, `&w=${track.waits.count}&wm=${track.waits.ms}`);
            track.waits = { count: 0, ms: 0 };
        }
    }
}, LISTEN_BEAT_MS);

window.addEventListener('pagehide', () => tracks.forEach(endListen));

document.addEventListener('visibilitychange', () => {
    if (document.visibilityState !== 'visible') return;
    if (activeTrack && activeTrack.audio && !activeTrack.audio.paused) updatePlayhead(activeTrack);
    resumeAfterInterruption('visible');
});
window.addEventListener('focus', () => resumeAfterInterruption('focus'));
window.addEventListener('pageshow', () => resumeAfterInterruption('pageshow'));
window.addEventListener('online', () => resumeAfterInterruption('online'));
if (navigator.audioSession && navigator.audioSession.addEventListener) {
    navigator.audioSession.addEventListener('statechange', () => {
        if (navigator.audioSession.state === 'active') resumeAfterInterruption('session');
    });
}

// Set active track (and optionally set seekTo and/or open player)
const params = parseHashParams();
if (params) {
    setActive(params.track);

    if (params.time !== undefined) {
        params.track.seekTo = params.time;
    }

    open(params.track);
    if (listenButtonLabel) listenButtonLabel.textContent = idleListenLabel(params.track);

    // Announce to screenreaders that the docked player is present
    dockedPlayer.status.setAttribute('aria-label', PLAYER_JS_T.playerOpenWithXxx(params.track.title.textContent));
} else if (savedResume()) {
    const resume = savedResume();

    setActive(resume.track);
    resume.track.seekTo = resume.position;
    open(resume.track);
    if (listenButtonLabel) listenButtonLabel.textContent = idleListenLabel(resume.track);

    dockedPlayer.status.setAttribute('aria-label', PLAYER_JS_T.playerOpenWithXxx(resume.track.title.textContent));
} else {
    const firstStreamableTrack = tracks.find(track => track.audio);

    if (firstStreamableTrack) {
        setActive(firstStreamableTrack);
    }
}

const waveformRenderState = { widthRem: 0 };

function waveforms(minWidth) {
    const baseFontSizePx = parseFloat(
        window.getComputedStyle(document.documentElement)
              .getPropertyValue('font-size')
              .replace('px', '')
    );

    let maxWaveformWidthRem = (minWidth - WAVEFORM_WIDTH_PADDING_REM) / baseFontSizePx;
    let relativeWaveforms = maxWaveformWidthRem > BREAKPOINT_REDUCED_WAVEFORM_REM && !document.querySelector('[data-disable-relative-waveforms]');

    if (waveformRenderState.widthRem >= maxWaveformWidthRem - WAVEFORM_WIDTH_TOLERANCE_REM &&
        waveformRenderState.widthRem <= maxWaveformWidthRem + WAVEFORM_WIDTH_TOLERANCE_REM) return;

    const longestTrackDuration = parseFloat(document.querySelector('[data-longest-duration]').dataset.longestDuration);

    for (const track of tracks) {
        if (!track.waveform) { continue; }

        const peaks = track.waveform.peaks;
        const trackDuration = parseFloat(track.waveform.input.max);

        let waveformWidthRem = maxWaveformWidthRem;

        if (relativeWaveforms) {
            waveformWidthRem *= (trackDuration / longestTrackDuration);
        }

        // Render the waveform with n samples. Prefer 0.75 samples per pixel, but if there
        // are less peaks available than that, sample exactly at every peak.
        // 1 samples per pixel = More detail, but more jagged
        // 0.5 samples per pixel = Smoother, but more sampling artifacts
        // 0.75 looked like a good in-between (on my low-dpi test screen anyway)
        const preferredNumSamples = Math.round(0.75 * waveformWidthRem * baseFontSizePx);
        const numSamples = Math.min(preferredNumSamples, peaks.length);

        const prevY = WAVEFORM_PADDING_EM + (1 - peaks[0]) * WAVEFORM_HEIGHT;
        let d = `M 0,${prevY.toFixed(2)}`;

        let yChangeOccured = false;
        for (let sample = 1; sample < numSamples; sample += 1) {
            const factor = sample / (numSamples - 1);
            const floatIndex = factor * (peaks.length - 1);
            const previousIndex = Math.floor(floatIndex);
            const nextIndex = Math.ceil(floatIndex);

            let peak;
            if (previousIndex === nextIndex) {
                peak = peaks[previousIndex];
            } else {
                const interPeakBias = floatIndex - previousIndex;
                peak = peaks[previousIndex] * (1 - interPeakBias) + peaks[nextIndex] * interPeakBias;
            }

            const x = factor * waveformWidthRem;
            const y = WAVEFORM_PADDING_EM + (1 - peak) * WAVEFORM_HEIGHT;

            // If the y coordinate is always exactly the same on all points, the linear
            // gradient applied to the .playback path does not show up at all (firefox).
            // This only happens when the track is perfectly silent/same level all the
            // way through, which currently is the case when with the disable_waveforms option.
            // We counter this here by introducing minimal jitter on the y dimension.
            const yJitter = (y === prevY ? '1' : '');

            d += ` L ${x.toFixed(2)},${y.toFixed(2)}${yJitter}`;
        }

        const svg = track.waveform.svg;

        svg.setAttribute('viewBox', `0 0 ${waveformWidthRem} 1.5`);
        svg.setAttribute('width', `${waveformWidthRem}em`);
        svg.querySelector('path.base').setAttribute('d', d);
        svg.querySelector('path.playback').setAttribute('d', d);
        svg.querySelector('path.seek').setAttribute('d', d);
    }

    waveformRenderState.widthRem = maxWaveformWidthRem;
}
