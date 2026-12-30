<!--
    SPDX-FileCopyrightText: 2026 fairmixes contributors
    SPDX-License-Identifier: CC0-1.0
-->

# Debug trace (a flag)

Extra detail for finding out why a play failed on a particular phone. It is **off by default** and
is switched on per device: open any page with `?debug=1` (the device remembers it in
`localStorage`), and `?debug=0` clears it. Ask the listener to open the site once with `?debug=1`.
(It began as a temporary build, `v0.0.0-debug-N` tags from `debug/play-trace`; those are gone.)
Debug images are the exception: the builder sets the flag on for everyone when its image tag contains `-debug`
(the `FAIRMIXES_DEBUG=1` build argument), so listeners who cannot be asked to do anything are traced too.
`?debug=0` does not turn it off there.
The server's debug log lines are always on: they are one line per audio request and per probe.

## What it adds

- **With the flag, a trace id per page load**, on every listen beacon (`tid`) and in the `traceparent` header of
  the path probe.
- **A path probe**: `GET /_t?s=<session>&n=<n>` with `traceparent: 00-<trace id>-<span>-01`, sent
  at every play. Traefik continues the trace, so the probe's spans sit under the client's trace id.
  `x-fairmixes-bypass` keeps the service worker out of its way.
- **A timeline** of the media events (`tap`, `loadstart`, `loadedmetadata`, `canplay`, `playing`,
  `waiting`, `stalled`, `suspend`, `abort`, `emptied`, `error`, `sourceerror`, `pause`, `seeking`,
  ...), each `<ms since page start>:<name>.<readyState>-<networkState>`, plus
  `probe<ms>ms<status>`. It goes with every `fail` beacon as `tl`, logged as `timeline`.
- **`gave-up`**: a `fail` reason for playback paused within 3 s of starting without moving 1 s.
- **A debug line per audio request and probe** in nginx's output (always, not only with the flag), starting `{"dbg":1`: URI,
  status, bytes sent, `request_time`, `range`, `cf_ray`, `traceparent`, `client`, `connection`.

## What it found

On 20 Dec 2026 one iPhone listener (Safari 27.2) produced 19 `gave-up` failures. Each timeline
read: `playing`, then `pause` and `ended` about 3 ms later, then the player's reset. The audio was
Opus (modern Safari picks it, the mp3 comes second); the server, Cloudflare, Traefik and Linkerd
were healthy (every audio request answered in well under a second, probe round trips 88 to
686 ms). The player now treats playback that ends within 500 ms of starting as a failed source and
moves to the next one (`fallback:mp3`).

## Following one failure

1. Find it: `"event":"fail"` lines carry `reason`, `detail`, `tid`, `timeline`.
2. nginx's side: the `{"dbg":1` lines of the same client around that time (by `client`, or by
   `traceparent`'s trace id for the probe). `request_time` of the 2-byte `bytes=0-1` request is
   the time to first byte.
3. Traefik's side: its access log (`Cf-Ray`, `Duration`, `OriginDuration`) and, in VictoriaTraces,
   the trace for the probe (`tid`).
4. Linkerd: spans from the web pod's proxy, once its egress to the collector is allowed.

## Removing it

Delete the `v0.0.0-debug-*` tags and the `debug/play-trace` branch, and remove the temporary
egress rule from the deployment manifests.
