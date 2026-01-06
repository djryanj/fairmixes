<!--
    SPDX-FileCopyrightText: 2026 Simon Repp
    SPDX-License-Identifier: CC0-1.0
-->

# Translations and translate tool

This crate contains the translations used in faircamp, as well as a binary
that generates the translate tool – a static website that allows adding new
translations and reviewing existing translations for faircamp.

## Translate tool

To generate the translate tool run its binary **from the root directory of the
repository**, passing a single argument – the folder to which the translate tool
should be written.

**Take extra care specifying the path to that folder, as this directory
gets wiped and rewritten in the process.**

`cargo run --bin faircamp-translate -- /path/to/translate/tool/danger/will/be/wiped`

Emphasis again: Make sure to run this from the root directory of the repository.
