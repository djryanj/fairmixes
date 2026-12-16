<!--
    SPDX-FileCopyrightText: 2026 fairmixes contributors
    SPDX-License-Identifier: CC0-1.0
-->

# Contributing

Thank you for helping. fairmixes is a small fork of [Faircamp](https://codeberg.org/simonrepp/faircamp)
for publishing long DJ mixes, so the first question for any change is **whose it is**:

- **A problem in Faircamp itself** (themes, manifests, the editor, audio you would also have
  with an album) belongs [upstream](https://codeberg.org/simonrepp/faircamp). Take it there,
  following their own contribution policy.
- **A problem in what this fork adds or packages** (resume playback, AAC, the container images,
  `build-site.sh`, the tests) belongs here.
- Not sure? Open an issue here and say so.

## Reporting problems and asking for things

Open a GitHub issue. For a bug, say what you ran (the image tags or the commit), what you
expected, and what happened; an audio file that reproduces it is gold, but never attach one you
do not have the right to share. Feature requests are welcome: say what you are trying to do with
a long mix, not only the change you have in mind.

## Making a change

Read [`CLAUDE.md`](CLAUDE.md) first; it is short, and it holds the decisions this project has
already made. The ones that matter most:

- **Tests first.** Write the failing test, see it fail for the right reason, then make it pass.
  The suite in [`fairmixes/harness/`](fairmixes/harness/) runs the real builder and web images:
  build the images (see the Dockerfiles in [`fairmixes/docker/`](fairmixes/docker/)), then
  `npm ci && npm test && npm run test:e2e` there; the Rust unit tests run with
  `docker build --target test -f fairmixes/docker/builder.Dockerfile .`. A change is not done until the player tests
  pass against a real built site, not only the unit tests.
- **Keep changes to Faircamp's own files small and isolated**, so merging its releases stays
  cheap. Every Faircamp file you change is listed, with the reason, in
  [`fairmixes/CHANGES-FROM-UPSTREAM.md`](fairmixes/CHANGES-FROM-UPSTREAM.md) in the same commit.
  Keep Faircamp's copyright and SPDX headers as they are.
- **Comments say _why_, not _what_.** No abstractions, options or error handling for cases that
  cannot happen yet.
- **Nothing private in a public repository:** no hostnames, internal repository names, cluster
  details, addresses or secrets in code, docs, comments, commits or PR text.
- **Commits** follow conventional commits (`feat(player): …`, `fix(core): …`, `docs: …`). Work on a
  branch and open a pull request; do not commit to `main`.

## AI-assisted contributions

This project is itself built with an AI coding assistant, so contributions made with such tools
are welcome here. The standard is the same as for any other change: you understand it, you have
tested it, and you can answer for it. Say so in the pull request if a tool wrote a meaningful
part, and keep the tool's `Co-Authored-By` line in the commit.

**Faircamp's own policy is different.** Its contribution guidelines ask contributors not to use
LLM tools, and that is the maintainers' decision to make for their project. Respecting it means
that changes made here with such tools are **not** sent upstream, and that you should not send
them there either. If you want something from this fork to reach Faircamp, write it again by
hand, in line with their policy.

## Code of conduct

Be kind. The [code of conduct](CODE_OF_CONDUCT.md) applies in every space this project has.

## License

By contributing you agree that your contribution is licensed under the
[AGPL-3.0-or-later](LICENSES/AGPL-3.0-or-later.txt), like the rest of the project.
