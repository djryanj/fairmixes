# Features

Built on [Faircamp](https://codeberg.org/simonrepp/faircamp); see `../CHANGES-FROM-UPSTREAM.md`
for exactly what differs.

## Roadmap (in order)

1. **Bootstrap**: repo, upstream history, docs, devcontainer, image CI, both images verified (a real build under the production restrictions). _(done)_
2. **Harness**: fixture generator, baseline tests green on stock 2.0.2, known-gap tests,
   weekly upstream-merge canary. _(done; Rust unit tests arrive with AAC)_
3. **Resume playback** across navigation for long mixes. _(done)_
4. **AAC**: `.m4a`/`.aac` input, AAC downloads in MP4, passthrough streaming.
5. **Deploy**: point the deployment manifests at the two images and update the operations docs.

## Later / candidates

- Media Session API (lock-screen controls and seeking on phones).
- Offering the resume and AAC patches upstream on Codeberg.
