# Listen tracking

How many people listen to a mix, and who is listening right now, without a backend, a database,
cookies or a third-party service.

## What the player reports

While a track plays, `renderer/assets/player.js` sends small `POST /_l` requests (with
`navigator.sendBeacon`, so they survive leaving the page) to the site it is served from:

| `e=` | when |
|---|---|
| `play` | playback starts (once per listening stretch, not again after a buffering stall) |
| `beat` | every 30 s while playing |
| `stop` | the visitor pauses, the track ends, another track starts, or the page is left |
| `fail` | a play did not work (see below) |
| `info` | something worth knowing that is not a failure: `interrupted:<visibility>` (a pause the visitor did not ask for), `resume:<trigger>` (an automatic resume was tried), `resumed`, `watchdog:<ms>` and `reconnect:error` (the stall watchdog reloaded the track) |

A `beat` also carries `w` (how many times the audio waited for data since the last beat) and `wm` (how many milliseconds in total), logged as `waits` and `wait_ms`: a beat with `wm` of a few seconds is a listener who heard blips. The other query fields are `a` (age: only on events the player held back while offline, see below), `s` (session), `t` (track number on the page), `p` (position in
seconds), `d` (duration in seconds) and `u` (the page's path).

**Privacy.** The session id is 12 random characters made when the page loads and kept in memory
only: no cookie, nothing that links two visits. While the browser is offline (a downloaded mix on a
plane) events wait in `localStorage` and are removed as they are sent; nothing is stored otherwise. The beacon log line has the
event, the session, the track, the position, the duration, the page and the `User-Agent`; it
has no IP address (the ordinary access log does). A site that wants no tracking at all can
remove the `location = /_l` block from `fairmixes/docker/nginx.conf`: the player ignores a
failed report, and nothing else depends on it.

## When a play does not work

A `fail` event carries `r` (the reason) and `x` (the state of the audio element), and is sent once
per reason, track and page load. Reasons: `play-rejected:<Name>` (the browser refused `play()`,
e.g. `NotAllowedError`; the button goes back to its idle state instead of spinning), `error:<code>`
(the audio element reported a MediaError, 1 to 4) and `no-start` (10 s after a play was requested
nothing was playing: a stuck load, or a resume that never became seekable) and `stalled` (the audio element said it was playing, and five seconds later, and again ten seconds after that, the position had moved less than two; a seek in the meantime cancels the check: seen on iPhones). The detail reads
`rs<readyState>.ns<networkState>.sw<0|1: a service worker controls the page>.sk<0|1: a seek was
pending>.ec<error code>`. The log line has them as `reason` and `detail`:

```
kubernetes.container_name:nginx "\"event\":\"fail\""
```

## What the web server does

`fairmixes/docker/nginx.conf` answers a valid `POST /_l` (event `play`, `beat`, `stop`, `fail` or `info`) with
204 and writes one JSON line to stdout, separate from the access log (`escape=json`, so a
hostile value cannot forge a line). Anything else is ignored and not logged. One client (by
Cloudflare's `CF-Connecting-IP`) is limited to 2 requests a second with a burst of 20; the
excess gets 503 and is not logged.

A line looks like:

```json
{"time":"2026-12-17T14:11:23+00:00","event":"beat","session":"k3x9a1b2c4d5","track":"0","position":"95","duration":"3600","page":"/janice-pool-party-2026/","age":"","user_agent":"Mozilla/5.0 ..."}
```

## Counting (VictoriaLogs)

These were run against VictoriaLogs v1.56.0 (the version in the cluster at the time) with
synthetic events shaped like real ones, and gave the expected counts. In the cluster the line
arrives as the `_msg` of the nginx container's logs. The stream filters below
(`kubernetes.pod_namespace`, `kubernetes.container_name`) are that log store's field names.

A **listen** is a session with at least two heartbeats, that is at least about a minute of
playing. A listener who plays a few seconds and leaves is a start, not a listen.

Listens per mix, last 24 hours:

```
kubernetes.pod_namespace:mixes kubernetes.container_name:nginx _time:24h _msg:~"^\\{\"time\""
  | unpack_json from _msg | event:beat
  | stats by (page, session) count() as beats | filter beats:>=2
  | stats by (page) count() as listens
```

Listening right now (a session whose latest event in the last 90 s is not a stop):

```
kubernetes.pod_namespace:mixes kubernetes.container_name:nginx _time:90s _msg:~"^\\{\"time\""
  | unpack_json from _msg
  | stats by (session) row_max(_time, event, page) as last
  | unpack_json from last | filter event:!stop
  | stats by (page) count() as in_progress
```

Hours listened per mix (each heartbeat is 30 s):

```
kubernetes.pod_namespace:mixes kubernetes.container_name:nginx _time:24h _msg:~"^\\{\"time\""
  | unpack_json from _msg | event:beat
  | stats by (page) count() as beats | math beats*30/3600 as hours_listened
```

## Limits

- Counts are a lower bound: an ad blocker or a browser that drops beacons is not counted, and a
  listener whose network is gone when the page is left sends no `stop` (they fall out of "right
  now" after 90 s).
- Nothing identifies a returning visitor, by design: two visits are two sessions.
- A bot can POST to `/_l` directly. It then shows as a session with no advancing position; a
  stricter count can require that `position` grows from beat to beat.
- A listen made offline arrives when the network returns, `age` seconds after it happened (the log's
  own `time` is the arrival time). The queries above count by arrival; for a listen's real time subtract
  `age`. At most the latest 400 events are kept, so a very long flight may lose its first part.
