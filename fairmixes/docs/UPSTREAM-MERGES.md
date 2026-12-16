# Merging a Faircamp release

New Faircamp releases arrive as tags on the `upstream` remote. We merge them into `main`
(merge, not rebase: the repository is public). A weekly workflow does the same on a scratch
branch and runs the whole harness; a red run means that release needs attention first.

```
git remote add upstream https://codeberg.org/simonrepp/faircamp.git   # once
git config merge.ours.driver true                                      # once per clone
git fetch --tags upstream
git switch -c chore/merge-faircamp-X.Y.Z --no-track main
git merge X.Y.Z
```

## Files that are ours, not Faircamp's

`README.md`, `CHANGELOG.md` and `CONTRIBUTING.md` are rewritten for the fork, so
`.gitattributes` marks them `merge=ours`: a Faircamp release never overwrites them (the
`merge.ours.driver` setting above is what makes that work; the canary workflow and the
devcontainer set it). Their upstream versions are in git history and at
<https://faircamp.org/changes/>. When a release changes Faircamp's own text in them, read the
diff (`git diff main...X.Y.Z -- README.md CHANGELOG.md CONTRIBUTING.md`) in case something in it
affects us, and write our version by hand.

`.forgejo/` (Faircamp's Codeberg issue and pull request templates) is deleted here. If a release
modifies it, git reports a modify/delete conflict: resolve by deleting it again.

## Files that are Faircamp's, with a notice added

`CREDITS.md`, `ALTERNATIVES.md`, `ARCHITECTURE.md`, `BUILD.md`, `CODE_OF_CONDUCT.md`,
`docs/index.md` and `docs/topics/01-installation.md` carry a short fork notice. Keep it when
resolving a conflict, and take Faircamp's text for the rest. `CODE_OF_CONDUCT.md`'s enforcement
contact must stay ours, never Faircamp's.

## After the merge

1. Update the base version in `fairmixes/CHANGES-FROM-UPSTREAM.md` and the README.
2. Rebuild both images and run the full harness. A known-gap test that now fails is good news
   (Faircamp fixed it): replace it with a real test.
3. Keep Faircamp's SPDX headers and credits intact.
