<!--
    SPDX-FileCopyrightText: 2023-2026 Simon Repp
    SPDX-License-Identifier: CC0-1.0
-->

# Changelog

Rich release notes including screenshots, videos and detailed commit
information are also available at:

https://faircamp.org/changes/

## 2.0.2

Released on November 9, 2026

### Editor usability

- Pass over and display missing critical error metadata in graphical editor ([`54ea4b6`](https://codeberg.org/simonrepp/faircamp/commit/54ea4b699e03dfedf3dd095e6df325e5a205bd47)) (with [Alexander Mitzkus](https://zuggamasta.de))
- Reintroduce separate item folding/unfolding handles in the navigation (with [Alexander Mitzkus](https://zuggamasta.de))
  * Reintroduce separate item folding/unfolding handles in the navigation ([`39608ec`](https://codeberg.org/simonrepp/faircamp/commit/39608ec2f6e10dfe54e339ee8416dd45f90fb067))
  * Omit folding handles for editor navigation items without children ([`54b9af0`](https://codeberg.org/simonrepp/faircamp/commit/54b9af05ee775e4aa141f7a7339130ead764a77c))
- Constrain left/right arrow key shortcuts in navigation to fold/unfold only ([`10c5b5e`](https://codeberg.org/simonrepp/faircamp/commit/10c5b5e2ed4483a9a010d0f23e760024732c6e1f))
- Prototypically implement down/up movement with arrow keys in the navigation ([`c06ad8a`](https://codeberg.org/simonrepp/faircamp/commit/c06ad8a67983b26a18b4d76760838cbee1e56651)) (with [sknob](https://sknob.fr))
- Add explainer mentioning public site address prerequisite for embeds ([`2d8a430`](https://codeberg.org/simonrepp/faircamp/commit/2d8a4308a0dce7622ed39b8d0ffb22df64bc3ca5))
- Add explainers in editor for Feeds, More, Synopsis and other settings ([`5a85b87`](https://codeberg.org/simonrepp/faircamp/commit/5a85b870dac7c1e1be6498865f3d8ecb3fe3d68d))
- Provide contextual create actions for site also through the global site menu ([`94a1046`](https://codeberg.org/simonrepp/faircamp/commit/94a1046b56cccf2301f9649edf7e55c3536d6f01)) (with [CubeOfCheese](https://cubeofcheese.me))
- Use an ellipsis to hint at contextual actions for navigation items ([`fdc9618`](https://codeberg.org/simonrepp/faircamp/commit/fdc9618b589a434c63f17c40aa048f96084fc609)) (with [CubeOfCheese](https://cubeofcheese.me))
- Refine active/highlighted background shades for navigation items ([`8aae860`](https://codeberg.org/simonrepp/faircamp/commit/8aae8605df46b6ea5777a84550f7e5c0b0f65dbb))

### Theming widget

- Simultaneously render dark and light manifest changes in theming widget ([`80309b8`](https://codeberg.org/simonrepp/faircamp/commit/80309b8341a31ec41ae2bb96864b843bd1ee98cf))

### Fixes

- Implement release order as descending by release date, then ascending by title ([`ef9e3c8`](https://codeberg.org/simonrepp/faircamp/commit/ef9e3c8bd18d938ade1c4abdb6262f6b499afdf9)) (with [CubeOfCheese](https://cubeofcheese.me))
- Scale icons with editor base font size ([`649ab37`](https://codeberg.org/simonrepp/faircamp/commit/649ab373d2263289df33ee90b0249be2cf296e83))
- Omit empty track number containers, remove related excess padding ([`84b548c`](https://codeberg.org/simonrepp/faircamp/commit/84b548cb45f4f61236a4095a98587fc1633c3974)) (with [Christian Pacaud](https://www.christianpacaud.com))
- Escape html in synopsis in all page headers ([`2f75670`](https://codeberg.org/simonrepp/faircamp/commit/2f756701f4ccb9e4a1d28fef492e717462e7ad95)) (with [Christian Pacaud](https://www.christianpacaud.com))
- Safely handle arbitrary numbers in filenames when computing heuristic metadata ([`8893978`](https://codeberg.org/simonrepp/faircamp/commit/8893978fb49f136ba2d99bb087226a1e76827368)) (with [Lime Bar](https://mastodon.social/@limebar))
- Factor in homepage for links in compact multitrack/track identifier widgets ([`cc4e004`](https://codeberg.org/simonrepp/faircamp/commit/cc4e00442dd046a99a40bf3505826105022f3f3b))
- Add missing traversal of valid dirs in editor navigation ([`93d59a7`](https://codeberg.org/simonrepp/faircamp/commit/93d59a71cc4be2a7050b2c6fcbf43a5c59de8d71))
- Improve watcher error handling with checks, reporting and graceful failures ([`8d34372`](https://codeberg.org/simonrepp/faircamp/commit/8d343724f1f7a4582cb38f2c4a10eceb87318849)) (with [Johannes Burström](https://johannesburstrom.se), [CubeOfCheese](https://cubeofcheese.me))
- Correctly handle filesystem watcher events for the site directory itself ([`0477da6`](https://codeberg.org/simonrepp/faircamp/commit/0477da6327639e83388b4b5cefbc372779fe7dfd)) (with [Johannes Burström](https://johannesburstrom.se))
- Fix home link in footer for offline viewing ([incognitothief](https://codeberg.org/incognitothief))
  * fix footer links when offline ([`82ae26b`](https://codeberg.org/simonrepp/faircamp/commit/82ae26b800104dc4455c01b24af8bde54ba3b77b))
- Vertically align and wrap form fields for artists, aliases, download codes ([`bfeb9b5`](https://codeberg.org/simonrepp/faircamp/commit/bfeb9b50bef5bf433b41588f341ab08deb257807)) (with [frittate](https://codeberg.org/frittate))
- Gracefully exit and print error when the slint event loop can not be run ([`af1e7d9`](https://codeberg.org/simonrepp/faircamp/commit/af1e7d93bb0f4cd5941a130f4edfb2bf5236f9fd)) (with [satanne](https://438punk.house/@satanne))
- Consistently normalize all paths using dunce-based path canonicalization ([`9063a11`](https://codeberg.org/simonrepp/faircamp/commit/9063a11b23ce35b76936f1254edb27e621c92b5c)) (with [auroracub](https://codeberg.org/auroracub))
- Adjust copy link buttons on homepage to always only copy the index url ([`69d1b33`](https://codeberg.org/simonrepp/faircamp/commit/69d1b33b10d300a2cb7746774fd51c7ffbaee8e9)) (with [bran(...)pos](https://www.soundcrack.net))
- Introduce versioning for editor/launcher config files ([`4921d2e`](https://codeberg.org/simonrepp/faircamp/commit/4921d2e3a04f6bde50f9b48a2f9b8696b5b757a7))
- Fix excess horizontal margin on about screen with custom splash image ([`37464d5`](https://codeberg.org/simonrepp/faircamp/commit/37464d59c8e8254bd905a6a0072246800beb005b))
- Fix track extras collection ([`9ffbdff`](https://codeberg.org/simonrepp/faircamp/commit/9ffbdff30e8ac75e93323c685f3bb5baf80e9c17)) (with [Bryce Willey](https://codeberg.org/brycestevenwilley))
- Create multitrack manifest when one of two dirless tracks moves into track dir ([`ce2cc11`](https://codeberg.org/simonrepp/faircamp/commit/ce2cc1165e88e121e1bb60c4b0cd3e8902b113dc))
- Fix invalid prefix construction during feed rendering ([`4b3a517`](https://codeberg.org/simonrepp/faircamp/commit/4b3a517bd581c7c4d3136d2b615cbdbaf1fd04eb)) (with [rakoo](https://codeberg.org/rakoo))
- Fix redundant path separators in feed index urls ([`3fc58e9`](https://codeberg.org/simonrepp/faircamp/commit/3fc58e9689e6e5f7d6071f5d95629b06bb7c356b))
- Add missing software name in main layout generator meta tag ([`6f4ce59`](https://codeberg.org/simonrepp/faircamp/commit/6f4ce59abf9187eab439402681c9a437c7485177))
- Reinstate missing css for hiding playback icons on tracks when js is disabled ([`65a266c`](https://codeberg.org/simonrepp/faircamp/commit/65a266c3a62da5e9ae7d02a4bfb543e512234b5c)) (with [sknob](https://sknob.fr))
- Implement provisional solution for adding covers to dirless tracks in editor ([`cf04c55`](https://codeberg.org/simonrepp/faircamp/commit/cf04c55f9f129a2babcce07213cbb75a6c8d8615)) (with [nevokron](https://codeberg.org/nevokron))

### Misc

- Localize body/title and render opengraph metadata on redirect pages ([`0497925`](https://codeberg.org/simonrepp/faircamp/commit/0497925d663d80686191a0a78c5eb6b13956c6fc))
- Check and enforce prefix guarantees in debug builds ([`07abb54`](https://codeberg.org/simonrepp/faircamp/commit/07abb548649de6b3387e4dd8cf537d0669a14644))

### Translations

- Update finnish translations ([`281c89b`](https://codeberg.org/simonrepp/faircamp/commit/281c89b145b5832b8d48619a1c88d11a1528062e)) ([Teuvo Väisänen](https://teuvovaisanen.fi))
- Update italian translations ([`6798027`](https://codeberg.org/simonrepp/faircamp/commit/6798027b0b316447fdb2eacbfa9db5d1a1bce9b5)) ([Tommaso Croce](https://mastodon.uno/@toctoc))
- Update portuguese translations ([`c06ca6e`](https://codeberg.org/simonrepp/faircamp/commit/c06ca6e67f4616798d2a3c43975d5a746842cc9f)) (Camila Geirinhas)

### Maintenance and build process

- Replace stale opus-sys subdependency, update various dependencies ([`6349761`](https://codeberg.org/simonrepp/faircamp/commit/634976103052d80feb27ef73e5f8758f021b7283)) (with [Lee Tusman](https://leetusman.com))

### Documentation

- Update outdated video guides link in editor menu ([`db2ecdb`](https://codeberg.org/simonrepp/faircamp/commit/db2ecdbc4267310f086b4708b33cb5066e05185f)) (with [CubeOfCheese](https://cubeofcheese.me))
- Use adaptive patch version in docs header ([`4436934`](https://codeberg.org/simonrepp/faircamp/commit/44369347b51fae5442c9eb0dd5dd81de8d86fd57))

## 2.0.1

Released on October 1, 2026

### Fixes

- Fix incorrect, needlessly dynamic root prefix on multitrack embed (codes) page ([`4b7a1bc`](https://codeberg.org/simonrepp/faircamp/commit/4b7a1bc629539da9285856bee3164f2645782d38)) (with [Johannes Burström](https://johannesburstrom.se))
- Catch and discard player keyboard shortcut usage with modifier keys ([`73719e4`](https://codeberg.org/simonrepp/faircamp/commit/73719e417047c463be9067c0c1b89d7c9239fee5)) (with [Johannes Burström](https://johannesburstrom.se))
- Port missing hover capability checks to embeds.js ([`f862cac`](https://codeberg.org/simonrepp/faircamp/commit/f862cacb7c096e19827c6a870b75c386f4df7405))
- Update outdated documentation for external download access ([`4bd2041`](https://codeberg.org/simonrepp/faircamp/commit/4bd20412c8eeff1513d568d99dc1493e14fd7983)) (with [guesst](https://guesst.net))
- Fix labelled anchor link initialization parameters ([`47940a1`](https://codeberg.org/simonrepp/faircamp/commit/47940a1c87cec0a726c1b38cdb8119d64ca7d807)) (with [Christian Pacaud](https://www.christianpacaud.com))
- Add missing new tab hints for external page links ([`99b9717`](https://codeberg.org/simonrepp/faircamp/commit/99b9717d45b54a88d9677713af81052acfd333a5)) (with [Christian Pacaud](https://www.christianpacaud.com))
- Fix typo in cover generator select option values ([`cf0bb25`](https://codeberg.org/simonrepp/faircamp/commit/cf0bb256161952b260c98f48968b932beae6f4b9)) (with [Christian Pacaud](https://www.christianpacaud.com))
- Improve multiline field layout and size, reuse image description component ([`bba7521`](https://codeberg.org/simonrepp/faircamp/commit/bba7521f4db841c45296c339e98b79d18e95b1fd)) ([Johannes Burström](https://johannesburstrom.se))

### Translations

- Update swedish translations ([`9c10b1f`](https://codeberg.org/simonrepp/faircamp/commit/9c10b1fd7d3e55c92521d8a15baa788d35ca811e)) ([Johannes Burström](https://johannesburstrom.se))
- Update finnish translations ([`d268669`](https://codeberg.org/simonrepp/faircamp/commit/d268669f426e1438889b28b47b83595a2e65c72e)) ([Jukka 'Shrike' Kolehmainen](https://mementomori.social/@Shrike))
- Update french translations ([`3d6e7bd`](https://codeberg.org/simonrepp/faircamp/commit/3d6e7bd406242967bef82291b6ea73c724a631ca)) ([Christian Pacaud](https://www.christianpacaud.com))

## 2.0

Released on September 23, 2026

### Automatic migration to 2.0

- Implement and integrate automated migration from 1.x to 2.0 ([`532485c`](https://codeberg.org/simonrepp/faircamp/commit/532485c8710fcabd20e6af0762b32ca52b712c5f))
- Fix flat recursion in v1 site detection, fix indented example blocks ([`676a225`](https://codeberg.org/simonrepp/faircamp/commit/676a225392c7e8ca8b0b26f7cdbdadccaab4eae5))
- Place migration report file inside the migrated site target directory ([`d6c785e`](https://codeberg.org/simonrepp/faircamp/commit/d6c785e70996e5e4519b558258e531f399308f98))
- Polish migration flow, write report as plaintext file ([`4197207`](https://codeberg.org/simonrepp/faircamp/commit/419720769271ed7dc5a5b70c634429b8c1f2a38c))
- Exclude default build/cache directory omission from migration report ([`3836a50`](https://codeberg.org/simonrepp/faircamp/commit/3836a5042699e04a78daddfae194419f9869e87b))
- Detect and properly handle release directories without manifest in migration ([`90a585e`](https://codeberg.org/simonrepp/faircamp/commit/90a585e616206d428a22cfe923b0ce4d3337fc4b))
- Improve migration implementation and reporting around the catalog/site split ([`0e81ebd`](https://codeberg.org/simonrepp/faircamp/commit/0e81ebd155642ed03901917928e2b332e1ab99a0))
- Fill out empty migration report with completion meta message ([`a756031`](https://codeberg.org/simonrepp/faircamp/commit/a756031aa0c9e671ec91186ebdf4e5b991f610a4))
- Print migration reports directly in the CLI, tweak migration messages ([`f8d2787`](https://codeberg.org/simonrepp/faircamp/commit/f8d27872c9ef3d78b59b8fd84c228ed1353a0187))
- Add site.clean_urls documentation and respective migration report entry ([`c01046e`](https://codeberg.org/simonrepp/faircamp/commit/c01046e5a23acb1aed89f4c5c5b7871a31723c21))
- Extend/improve the date setting and catalog manifest migration report notices ([`f76f946`](https://codeberg.org/simonrepp/faircamp/commit/f76f9469a83808d53d1a116bffe2c7774f354571))
- Group identical events in migration report, provide origins, extend messages ([`cf96e26`](https://codeberg.org/simonrepp/faircamp/commit/cf96e269780928909caf2420c49799d1aa05af35))

Faircamp can automatically migrate your site for use with 2.0 – it detects 1.x
sites and opens a one-click wizard (desktop application) or suggests the
needed command for migrating (CLI).

### Graphical desktop application

Faircamp 2.0 introduces a graphical desktop application for editing and building
Faircamp sites! This new interface coexists with the command line interface –
both can be used interchangeably, even in parallel.

### Accessibility of the desktop application

- Iterate on key navigation and accessible properties ([`4c57190`](https://codeberg.org/simonrepp/faircamp/commit/4c571903407644169f717cff89bfc5f2f4847aa6))
- Facilitate accessible/keyboard navigation of pane menu ([`445c875`](https://codeberg.org/simonrepp/faircamp/commit/445c8756dd7d04027493848ccac04f9db16c7921))
- Add accessible landmarks and missing translation declarations ([`945ddea`](https://codeberg.org/simonrepp/faircamp/commit/945ddea8b83aeeea32d16387ac88732f05fcf9c1))

The desktop application is fully navigable by keyboard. All screens should
provide the most important landmarks for effectively navigating the
application with assistive technology. All non-decorative visual elements of
the interface should provide textual descriptions. There was no specific
accessibility auditing yet though, so any problem reports, feedback and
concrete suggestions for improvements are very welcome!

### Introducing the dedicated podcast layout

- Fully expose presentation and price settings in graphical interface ([`22af506`](https://codeberg.org/simonrepp/faircamp/commit/22af506a565eee4742e5b461494a23ba5372bfea))
- Implement scaffolding for conditional album/podcast multitrack rendering ([`868ce0c`](https://codeberg.org/simonrepp/faircamp/commit/868ce0c37e4ac716e523fb71e7ea5ba5409249de))
- Introduce dedicated podcast layout ([`bea469a`](https://codeberg.org/simonrepp/faircamp/commit/bea469a7993dc49f73a91d8181b888753bbebaf2))
- Update presentation setting docs ([`8e9ee29`](https://codeberg.org/simonrepp/faircamp/commit/8e9ee29aad2acea7324ce838862aebea753e50b0))

Multitrack release pages now support two different [presentation](https://faircamp.org/docs/2.0.0/reference/multitrack/index.html#multitrack.presentation)
modes: The existing default album layout, and the new podcast layout. In the
new podcast layout the track list includes synopsis texts, release dates, bigger
track covers, differently formatted duration info and much wider spacing between
tracks. Additionally its default ordering is reversed (newest tracks first),
although this can be configured with the
[multitrack.order](https://faircamp.org/docs/2.0.0/reference/multitrack/index.html#multitrack.order)
setting in both layouts now.

### Serving original audio formats for streaming and download

- Draft foundational architecture for 2.0 ([`7d1693b`](https://codeberg.org/simonrepp/faircamp/commit/7d1693ba27fc650ba479bfa74c77259d795886ec))

You can now use the "original" setting to serve your audio files to visitors
in exactly the format that you supplied, both for streaming and/or download
(or in other words, this setting bypasses transcoding).

### Label mode is gone – long live label mode!

- Introduce artist attribution, drop label mode and support artists ([`30ccf32`](https://codeberg.org/simonrepp/faircamp/commit/30ccf32d662355608c2592cf82d611ae58e52335))

Label model has so far been Faircamp's monolithic way to switch from a
presentation mode tailored for a single artist to one that is tailored for
multiple artists/projects. Among other things, [label_mode](https://faircamp.org/docs/latest/catalog-catalog-eno.html#label_mode)
would display artist names in release overviews, auto-create pages for "main artists" while allowing further configuration through the
[feature_support_artists](https://faircamp.org/docs/latest/catalog-catalog-eno.html#feature_support_artists)
and
[show_support_artists](https://faircamp.org/docs/latest/catalog-catalog-eno.html#show_support_artists)
settings, and enable further invisible routines relating to the automatic naming of the site and how links
would lead you back to to the homepage.

In 2.0, label mode's functionality has been reimplemented through different
mechanisms and settings, all with the aim of making the new approach more
intuitive, granular and flexible. There are many interconnected aspects to
this, but to name three cornerstones of this, going from conceptually
overarching to specific:

1) In 2.0 a Faircamp site can not only present an artist or label, it can also
present a single release, or even just a single track. If there is only a
single track on your site, Faircamp will automatically feature it directly on
the homepage now. Likewise, if your site contains multiple releases and a
single artist that is its sole author, Faircamp will automatically turn the
site into an artist site by making the artist page the homepage. And whenever
you want to manually intervene in this, the explicit homepage setting (for
[artists](https://faircamp.org/docs/2.0.0/reference/artist/index.html#artist.homepage),
[catalogs](https://faircamp.org/docs/2.0.0/reference/catalog/index.html#catalog.homepage),
[multitracks](https://faircamp.org/docs/2.0.0/reference/multitrack/index.html#multitrack.homepage) and
[tracks](https://faircamp.org/docs/2.0.0/reference/track/index.html#track.homepage)) lets you do just that.

2) Whether an artist page is generated or not now rests on a simple core
logic: If you explicitly create a directory and manifest for the artist –
which is anyhow required to provide even just a link or one-liner for the
artist – it gets its own page. There are no other magic rules for this
anymore, no complex automation settings to discover and grasp regarding when
artist pages are generated and when they aren't.

3) The [artist_attribution](https://faircamp.org/docs/2.0.0/reference/site/index.html#site.artist_attribution)
setting now allows you to discretely control whether artists should be shown alongside releases in overviews,
independent of whether the site is an "artist" or "label" site, or something else entirely.

### Introducing stand-alone tracks / "multitrack" is the new "release"

- Introduce mutable manifest backend, prototype functional graphical editing ([`8fb4f97`](https://codeberg.org/simonrepp/faircamp/commit/8fb4f972ae1feaac986dc4b1c61466eb10ea0ee6))

2.0 extends Faircamp's architecture, allowing for stand-alone tracks that do
not need to be contained in a "release" anymore. As a [track](https://faircamp.org/docs/2.0.0/reference/track/index.html) can now be a
release in itself, what was formerly called "release" (something that contains
tracks) is now called ["multitrack"](https://faircamp.org/docs/2.0.0/reference/multitrack/index.html).

Put another way: In 2.0 a single audio piece (a "single", an audiobook,
etc.) is a "track" and it can stand on its own. When you have multiple tracks
that belong together (tracks of an album, episodes of a podcast, etc.) you
now wrap them into a "multitrack" (which corresponds to what was formerly
called "release").

### Introducing adaptive mode for themes

- Implement adaptive theming and dark/light toggle, scope js against collisions ([`c81cdf6`](https://codeberg.org/simonrepp/faircamp/commit/c81cdf64c7df53857fa99acafe0e0c3f887dfac3))
- Draft foundational architecture for 2.0 ([`7d1693b`](https://codeberg.org/simonrepp/faircamp/commit/7d1693ba27fc650ba479bfa74c77259d795886ec))
- Adapt the theming widget to support adaptive theming ([`8666f2c`](https://codeberg.org/simonrepp/faircamp/commit/8666f2c5646a6598759af14ecc1b616e09f9e7c3))

Previously you could set up your themes either as dark or light. 2.0
introduces a third mode: Adaptive theming. Configure both a dark and a light
theme appearance at the same time (this also allows for different background
images for each). When someone visits your page, their system preferences
decide which theme they see – and they can also manually toggle between
dark/light using a button in the footer. This mode is the new default. On
migrated sites you can enable it through the [theme.mode](https://faircamp.org/docs/2.0.0/reference/universal/index.html#universal.theme.mode)
setting.

### Support for multiple, labelled external download links

- Draft download_access/download_links split setting for external downloads ([`6bde1a4`](https://codeberg.org/simonrepp/faircamp/commit/6bde1a4d6c8ab1dc342b81a6b666438fc3a248ca))
- Implement external download links modal for multiple download sources ([`38bf0e0`](https://codeberg.org/simonrepp/faircamp/commit/38bf0e02b992b4c36f8d45b9c43e51b63dd7cd59))
- Switch to labelled download links, expose in editor, refactor validation ([`a57724c`](https://codeberg.org/simonrepp/faircamp/commit/a57724c94a24f81d428ba6b6202f02e159b786f8))

You can now specify multiple external [download links](https://faircamp.org/docs/2.0.0/reference/universal/index.html#universal.download_links)
for releases and tracks. Download links can optionally be labelled now.

### Visibility settings and conditional browse/search navigation

- Merge visibility properties into a single, defaultable setting ([`c68c0e6`](https://codeberg.org/simonrepp/faircamp/commit/c68c0e645089ba472e449f54c4ad51ed72839c4e))
- Introduce and factor in external/local page setting for all object types ([`270f372`](https://codeberg.org/simonrepp/faircamp/commit/270f372472e79921d1102f9de6f470a6c792a4d4))
- Generalize searchability as discoverability, render browser conditionally ([`8842bc5`](https://codeberg.org/simonrepp/faircamp/commit/8842bc5b37725d8363cc50019f34b59e3023915e))
- Add and expose local_page/searchable setting for all types ([`ddfe3e6`](https://codeberg.org/simonrepp/faircamp/commit/ddfe3e6e9df505d4f2966ac729a5ea39db7deec1))
- Implement tree update cascades, add offline options, encapsulate icons ([`a350cf3`](https://codeberg.org/simonrepp/faircamp/commit/a350cf326b1c076e159ec7657df4b312fa4fd52c))

The new, unified [visibility](https://faircamp.org/docs/2.0.0/reference/universal/index.html#universal.visibility)
setting expands the previous unlisted/not unlisted
state into four distinct states: Featured (openly accessible and included in
browse/search navigation), Public (openly accessible but excluded from
browse/search navigation), Unlisted (don't publicly link to item) and Offline
(do not include in site). When all entities on a faircamp site are
non-featured, the browse/search navigation automatically disappears.

### Non-streamable and no-audio tracks

- Implement track.streamable setting and unplayable tracks in general ([`896272c`](https://codeberg.org/simonrepp/faircamp/commit/896272cca6345c9be8df95a866bf159b4cff2260))

Tracks can now be explicitly set as non-streamable with the [track.streamable](https://faircamp.org/docs/2.0.0/reference/track/index.html#track.streamable)
setting or be created without an audio file to begin with (which can be added later too).

### Extended podcast settings and full spec compliance

- Simplify podcast category representation, implement podcast settings in editor ([`25cea99`](https://codeberg.org/simonrepp/faircamp/commit/25cea990ce35df71258319e37f9d62b818694734))
- Trim category/subcategory when parsing podcast category strings ([`57c139d`](https://codeberg.org/simonrepp/faircamp/commit/57c139d5c7fab0f89cdc9a8a86a441883c17757d))
- Always render and default itunes:explicit setting to false ([`52dd52a`](https://codeberg.org/simonrepp/faircamp/commit/52dd52aba76c4596ab43aacb90d03256713b478e))

You can now configure [podcast.categories](https://faircamp.org/docs/2.0.0/reference/universal/index.html#universal.podcast.categories)
for your podcast feed(s). Explicit content can be tagged through [podcast.explicit](https://faircamp.org/docs/2.0.0/reference/universal/index.html#universal.podcast.explicit)
and is now communicated in podcast feeds (itunes:explicit).
By default, streams are marked non-explicit.

### Universal Settings

- Introduce universal defaults ([`23a2bb5`](https://codeberg.org/simonrepp/faircamp/commit/23a2bb55a38392e6a0c4385cdaa661b1ff8e141f))

The new [universal settings](https://faircamp.org/docs/2.0.0/reference/universal/index.html)
allow you to set certain options across all objects
to which they apply. For instance, instead of separately specifying download formats for
multitrack and track objects with [multitrack.download_formats](https://faircamp.org/docs/2.0.0/reference/multitrack/index.html#multitrack.download_formats)
and [track.download_formats](https://faircamp.org/docs/2.0.0/reference/track/index.html#track.download_formats)
you can now specify [\*.download_formats](https://faircamp.org/docs/2.0.0/reference/universal/index.html#universal.download_formats)
to do it in one declaration.

### Tags

- Redesign and implement tag customization for 2.0 ([`283a84d`](https://codeberg.org/simonrepp/faircamp/commit/283a84df29533658f77ac3888d4279105c0ba54f))
- Update and improve technical documentation for tags ([`8f34ea6`](https://codeberg.org/simonrepp/faircamp/commit/8f34ea61934a18944e39160d147037330371b555))
- Update tags setting migration routine to latest tags.mode setting spec ([`329cc22`](https://codeberg.org/simonrepp/faircamp/commit/329cc22e10160ffcacb0f58e3542591d24c49be7))

The tags setting has been split up into a new, subtly different constellation
of settings, which now allow fine-grained control over tag rewriting without
having to specify all tags that should be rewritten. For an overview take a look at
[tags.mode](https://faircamp.org/docs/2.0.0/reference/track/index.html#track.tags.mode).

### New date/time metadata: released, published, updated

- Add and expose release date and last update fields, drop sort-only date field ([`d22ae80`](https://codeberg.org/simonrepp/faircamp/commit/d22ae8043fab7f59d17bdd085c8752708e07e2f5))
- Add published setting, adopt consistent released/updated companion terminology ([`8a1704c`](https://codeberg.org/simonrepp/faircamp/commit/8a1704cc8d392c9dca8066697c858d04d7862121))
- Make track numbers optional, add auto-ordering, published/updated in feeds ([`04e1d1f`](https://codeberg.org/simonrepp/faircamp/commit/04e1d1fea8b31300cc890e022876e803cbd99f23))

Faircamp now has three new date/time metadata fields:
[released](https://faircamp.org/docs/2.0.0/reference/multitrack/index.html#multitrack.released)
(the date of release on the faircamp site or anywhere else),
[published](https://faircamp.org/docs/2.0.0/reference/multitrack/index.html#multitrack.published)
(the date/time of first publication on the faircamp site) and
[updated](https://faircamp.org/docs/2.0.0/reference/multitrack/index.html#multitrack.updated)
(the date/time of the last update of the respective item on the faircamp site).

These three new settings replace the former [date](https://faircamp.org/docs/1.7.0/releases-release-eno.html#date)
setting and now also apply to tracks (released) or even artists, catalogs and
tracks as well (published/updated). At this point they are mostly used for feeds,
but in upcoming versions will likely also be used more widely and visibly on the site itself.

### New automatic and configurable homepage setting

- Register a critical error when multiple entities are set as homepage ([`25b4616`](https://codeberg.org/simonrepp/faircamp/commit/25b4616a726d01e5005c5cc844f40c9f195a4c75))
- Rename index_page as homepage setting, add dedicated homepage icon ([`8dd7dad`](https://codeberg.org/simonrepp/faircamp/commit/8dd7dad524f799191b60b1dcf59c80e830caf816))
- Draft foundational architecture for 2.0 ([`7d1693b`](https://codeberg.org/simonrepp/faircamp/commit/7d1693ba27fc650ba479bfa74c77259d795886ec))
- Factor in visibilities and nested tracks when auto-selecting the homepage ([`2fe98ae`](https://codeberg.org/simonrepp/faircamp/commit/2fe98aed459b9de8d9ca93cdf9d368bc231e21af))
- Automatically set or add homepage when not expliclity set by user ([`61a924f`](https://codeberg.org/simonrepp/faircamp/commit/61a924f185a82df798cc3d1ba21e600ddd3fe561))
- Redirect permalinks for pages that are rendered as the homepage ([`d265720`](https://codeberg.org/simonrepp/faircamp/commit/d2657208ff0c2ff298487cd98b71112b37ddbabd))

Any page can be the homepage now –
[artist](https://faircamp.org/docs/2.0.0/reference/artist/index.html#artist.homepage),
[catalog](https://faircamp.org/docs/2.0.0/reference/catalog/index.html#catalog.homepage),
[multitrack](https://faircamp.org/docs/2.0.0/reference/multitrack/index.html#multitrack.homepage)
or
[track](https://faircamp.org/docs/2.0.0/reference/track/index.html#track.homepage).
Faircamp automatically picks your homepage based on your content if you don't
explicitly configure it, for instance: If you only have one release, it will
be directly on the homepage by default. The permalink-based URL of any object
now redirects to the homepage when an item is set as the homepage.

### Paycurtain without payment info

- Always render paycurtain, use a default text as fallback payment info ([`4e8f161`](https://codeberg.org/simonrepp/faircamp/commit/4e8f16135c4f1bb281ffe42e60809c968a0aa7ce))
- Remove obsolete payment info presence checks when rendering download buttons ([`71ceba8`](https://codeberg.org/simonrepp/faircamp/commit/71ceba8d6a0bf5b0db81e0afae5337a93384f129))
- Update/correct warnings related to missing payment info ([`49ebec0`](https://codeberg.org/simonrepp/faircamp/commit/49ebec0a33e6e4bfc7ec3de6b997e5f7cb4115ab))

When you have [enabled a paycurtain](https://faircamp.org/docs/2.0.0/reference/multitrack/index.html#soft-paycurtain)
but not provided [payment info](https://faircamp.org/docs/2.0.0/reference/universal/index.html#universal.payment_info), the
paycurtain is now rendered anyway, containing a generic default text
instructing users to look for payment or donations links on the site.

### Clean URLs are now opt-in

- Make clean urls opt-in, wire up --no-clean-urls cli flag again ([`f895591`](https://codeberg.org/simonrepp/faircamp/commit/f89559197602db747200d7e8f31b8bfa2410aec6))
- Add site.clean_urls documentation and respective migration report entry ([`c01046e`](https://codeberg.org/simonrepp/faircamp/commit/c01046e5a23acb1aed89f4c5c5b7871a31723c21))

Faircamp now produces long-time-archiving-friendly builds, which are directly viewable from
disk, out of the box. The [site.clean_urls](https://faircamp.org/docs/2.0.0/reference/site/index.html#site.clean_urls)
setting allows opting in to clean urls through a manifest setting now. Additionally,
the --no-clean-urls flag allows overriding/disabling clean urls for (e.g.) the automatic
creation of archivable builds in automated pipelines and backup routines.

### Speed controls as track-level setting

- Reimplement speed controls as runtime-dynamic, track-level exclusive setting ([`933793f`](https://codeberg.org/simonrepp/faircamp/commit/933793f4d601c574840f901c28d75d1f9a189fc1))

Speed controls can now be [enabled/disabled at the track level](https://faircamp.org/docs/2.0.0/reference/track/index.html#track.speed_controls).
The respective controls are rendered enabled/disabled in the player at runtime.

### Revised and customizable track ordering

- Trial an exploratory multitrack.order setting ([`46993bb`](https://codeberg.org/simonrepp/faircamp/commit/46993bb48231308dbeae42bca55e86e5cdf56c30))
- Make track numbers optional, add auto-ordering, published/updated in feeds ([`04e1d1f`](https://codeberg.org/simonrepp/faircamp/commit/04e1d1fea8b31300cc890e022876e803cbd99f23))

Track order is now heuristically determined: If there are track numbers on
most tracks, they control ordering. If there are release dates on even more
tracks, they control ordering instead. Etc. Beyond this, ordering can be
customized for each release, supporting many different ordering options:
[multitrack.order](https://faircamp.org/docs/2.0.0/reference/multitrack/index.html#multitrack.order)

### Expanded artist overrides

- Add artists setting as multitrack/track/universal default ([`e5e5fd8`](https://codeberg.org/simonrepp/faircamp/commit/e5e5fd8a07d92c9b4a40eef549ca7da29eeed063))

With the new defaults system you can override [artists](https://faircamp.org/docs/2.0.0/reference/universal/index.html#universal.artists)
throughout the entire site (or for arbitrary subdirectories, etc.)

### A completely overhauled command line interface

- Reboot CLI as primarily command-based interface, drop exclude/include patterns ([`6ee3b2f`](https://codeberg.org/simonrepp/faircamp/commit/6ee3b2fcf8400f1d8826e807b53d4062b6e690b2))
- Update docs for new cli and latest graphical editor changes ([`4e33696`](https://codeberg.org/simonrepp/faircamp/commit/4e33696fbbd331ce5f1c257904403704334ceef6))
- Fix missing "for" in clean cache/build prompts ([`e161a4b`](https://codeberg.org/simonrepp/faircamp/commit/e161a4b1997a8ff4d098527ef0ccc3d833a8b20c))
- Conditionally/dynamically hide console window in the Windows desktop edition ([`4c27142`](https://codeberg.org/simonrepp/faircamp/commit/4c271422c63891393a499310dece47d45fab5081))

The command line interface has been cleaned up, improved and redesigned as a primarily
command-based interface. For example: "faircamp" is now "faircamp build",
"faircamp --preview" is now "faircamp preview", "faircamp --wipe-build" is now "faircamp clean build",
etc. All prominent, accident-prone operations have been outfitted with safety confirmations, at the same
time the new --non-interactive option allows disabling these prompts for use in fully automated scripts.

### Hotlinking protection settings merged

- Merge freeze/rotate_download_urls setting into combined url_seed setting ([`c4863b9`](https://codeberg.org/simonrepp/faircamp/commit/c4863b96e573e8e2af3d4b0eeedeff6d6b02a5c9))

In 2.0 the previous freeze_downloads_urls and rotate_download_urls settings have been
combined into a single [url_seed](https://faircamp.org/docs/2.0.0/reference/site/index.html#site.url_seed)
setting.

### Documentation reboot

- Reboot docs with new search, page nav, design refresh and much updated content ([`e606eeb`](https://codeberg.org/simonrepp/faircamp/commit/e606eeb8ec1b3d1300c5ed9febf3d3822d18e04e))
- Resolve clipped menu items, dead links and missing settings in docs ([`c2fed6b`](https://codeberg.org/simonrepp/faircamp/commit/c2fed6b8d2028c87b5f9bcfa7b12756a104805c5))
- Bundle Stack Sans Headline font with docs, minor font assignment tweaks ([`95d442a`](https://codeberg.org/simonrepp/faircamp/commit/95d442ad9236da4dddfb492b3ad18ec0537f0508))
- Revise docs in preparation of the 2.0 beta ([`ca3c109`](https://codeberg.org/simonrepp/faircamp/commit/ca3c109c1dd3b422ba9f9d4801a65868c9782e17))
- Document the site directory rules for 2.0 ([`885340d`](https://codeberg.org/simonrepp/faircamp/commit/885340dd355360a14a4a4b377a46bee1c0edc45e))
- Document programmatic access to the site tree, misc minor tweaks ([`25a4808`](https://codeberg.org/simonrepp/faircamp/commit/25a4808f164b7f0cf21ddba1f740137bd0975146))
- Add keyboard shortcut for search in docs, tweak local-only hint ([`199a86f`](https://codeberg.org/simonrepp/faircamp/commit/199a86fd2c676878fbab551b5439cb0f5f907c35))
- Support multi-keyword search in docs ([`bb7a455`](https://codeberg.org/simonrepp/faircamp/commit/bb7a4559f67471ce4e97ca53a454518475f15bd2))
- Extend documentation with a podcast example ([`69b658e`](https://codeberg.org/simonrepp/faircamp/commit/69b658ee08ff33fab6598150133e8bd38c8b3eb6))
- Add conditional latest section to docs, shorten docs overview ([`f3518a9`](https://codeberg.org/simonrepp/faircamp/commit/f3518a9d590a7859296f59e6abc23cf227e5fa78))
- Clear search query input on closing search dialog in documentation ([`38daead`](https://codeberg.org/simonrepp/faircamp/commit/38daead8f3dd588b03c7d68be3b8a74a660f5158))
- Document track.number setting, mention missing textual feeds setting value ([`2766e0e`](https://codeberg.org/simonrepp/faircamp/commit/2766e0eebea96bc6d15ab61de4e320aa17de762f))

The [documentation](https://faircamp.org/docs/2.0.0/index.html) has been completely overhauled for 2.0.
Among other things it now includes an in-page navigation and search functionality
(keyboard shortcut: "s"), which also allows searching by multiple keywords at
once (seperated by space). One of the more notable additions in content is a
[stand-alone podcast example](https://faircamp.org/docs/2.0.0/examples/podcast/index.html).
Starting with the Faircamp 1.7 to 2.0 transition, archived documentation for previous versions
will now be provided alongside that of the latest version. In other words, the documentation
for 1.7 is and will stay permanently available at [https://faircamp.org/docs/1.7.0/](https://faircamp.org/docs/1.7.0/) and this
will also apply for future versions as they are succeeded by newer ones.

### Releases, tracks and catalogs as external pages

The [external_page](https://faircamp.org/docs/2.0.0/reference/artist/index.html#artist.external_page)
setting is now available for
[catalogs](https://faircamp.org/docs/2.0.0/reference/catalog/index.html#catalog.external_page),
[releases](https://faircamp.org/docs/2.0.0/reference/multitrack/index.html#multitrack.external_page)
and
[tracks](https://faircamp.org/docs/2.0.0/reference/track/index.html#track.external_page) as well,
allowing you to "outsource" releases, tracks, or entire catalogs to external pages,
while still having them be discoverable through your faircamp site.

### Aliases and false aliases for artists

- Expose artist aliases/false aliases through graphical interface ([`0fc32d7`](https://codeberg.org/simonrepp/faircamp/commit/0fc32d7d80a0b001159915e2e8822fd0261797fb))

Artist aliases are now split into
[aliases](https://faircamp.org/docs/2.0.0/reference/artist/index.html#artist.aliases)
(different artist names that connect to one artist and are always shown – a new setting)
and [false aliases](https://faircamp.org/docs/2.0.0/reference/artist/index.html#artist.false_aliases)
(different names rewritten to a single name, the former alias setting).

### Site-wide links

- Introduce site.links setting ([`1f29802`](https://codeberg.org/simonrepp/faircamp/commit/1f298023473c2351db9c8349614fbf22826c9510))

The new [site.links](https://faircamp.org/docs/2.0.0/reference/site/index.html#site.links)
setting enables site-wide links, rendered in the footer.

### Simpler and shorter links syntax

- Switch to simpler, escape-free, optionally labelled link representations ([`a8e0120`](https://codeberg.org/simonrepp/faircamp/commit/a8e01206a32175b08d7827c9c722daecbce10dcc))
- Simplify and expose links, expose site title and language, drop multi options ([`d097ab0`](https://codeberg.org/simonrepp/faircamp/commit/d097ab05f6ab7315698b239a93f7c526426b1c08))

The manifest syntax for declaring [links](https://faircamp.org/docs/2.0.0/reference/multitrack/index.html#multitrack.links)
has been greatly simplified. rel-me linking is now supported through the
[site.metadata](https://faircamp.org/docs/2.0.0/reference/site/index.html#site.metadata)
setting using link tags rather than through links directly.

### Image description setting changes/improvements

- Image descriptions are now represented as separate manifest settings
  * Isolate image descriptions, implement image form components and persistence ([`7d30b36`](https://codeberg.org/simonrepp/faircamp/commit/7d30b360f2c00de36db34ab3f98dc4675d7a1e94))
- Image descriptions now support both inline and multiline values
  * Support both inline and multiline image descriptions ([`ebe5d91`](https://codeberg.org/simonrepp/faircamp/commit/ebe5d91f10782aa1a62c1bc1ff18e56e8bebb78c))

### Feed and feed settings improvements

- Rework and expose feeds setting in editor, improve setting removal usability ([`db6a4ce`](https://codeberg.org/simonrepp/faircamp/commit/db6a4ce0d66ee4f075924a031e81b39bcd0f483a))
- Make track numbers optional, add auto-ordering, published/updated in feeds ([`04e1d1f`](https://codeberg.org/simonrepp/faircamp/commit/04e1d1fea8b31300cc890e022876e803cbd99f23))

The "Generic RSS" feed is now called "Plain RSS", both for visitors on faircamp sites and in the respective
[setting](https://faircamp.org/docs/2.0.0/reference/universal/index.html#universal.feeds).
Furthermore the [feeds](https://faircamp.org/docs/2.0.0/reference/universal/index.html#universal.feeds)
setting now supports different, more versatile presets – textual feeds only, media feeds only, etc.
Feeds now also make use of the newly introduced
[published](https://faircamp.org/docs/2.0.0/reference/track/index.html#track.published)
and
[updated](https://faircamp.org/docs/2.0.0/reference/track/index.html#track.updated)
settings data.

### Favicon setting changes

- Turn favicon setting into a disable flag, expose in graphical interface ([`996dd47`](https://codeberg.org/simonrepp/faircamp/commit/996dd471113117bf55845b5386242b165dfc8494))

Custom favicons must now be included through the [site.assets](https://faircamp.org/docs/2.0.0/reference/site/index.html#site.assets)
and [site.metadata](https://faircamp.org/docs/2.0.0/reference/site/index.html#site.metadata)
setttings. The favicon setting itself has become a toggle to disable the native faircamp
favicon: [site.disable_favicon](https://faircamp.org/docs/2.0.0/reference/site/index.html#site.disable_favicon)

### Cover generators

- Switch to discrete and opaque cover generators, add process documentation ([`a3ab65e`](https://codeberg.org/simonrepp/faircamp/commit/a3ab65e4f89361db58db64fc7483b1dc1c843796))

You can now configure the cover generator used for procedural covers
using the [theme.cover_generator](https://faircamp.org/docs/2.0.0/reference/multitrack/index.html#multitrack.theme.cover_generator)
setting (most choices are currently somewhat similar and on the
experimental side though). Generated covers are fully opaque now, and generated either in their
configured dark or light variant – this is not tied to the theme anymore.
More diverse, fancy and polished cover generators will probably be added at some
point in the future.

### New "Extras Label" and new default for extra downloads

- Introduce universal defaults ([`23a2bb5`](https://codeberg.org/simonrepp/faircamp/commit/23a2bb55a38392e6a0c4385cdaa661b1ff8e141f))
- Implement extras label, improve archive dependency graph, fix language passing ([`09a8200`](https://codeberg.org/simonrepp/faircamp/commit/09a820070c989b2923aa3a2bb80f95faf523e45b))

Additional downloads can now be labelled in a custom way using the
[extras_label](https://faircamp.org/docs/2.0.0/reference/universal/index.html#universal.extras_label)
setting. The default availability of [extra downloads](https://faircamp.org/docs/2.0.0/reference/universal/index.html#universal.extra_downloads)
is now bundled+separate (instead of just bundled).

### Platform Integration/Link Previews based on Open Graph

Note: Content embeds are currently only configurable, but not yet implemented

- The "opengraph" setting is now the "platform integration" setting and includes "content embeds" (timeline player embeds)
  * Scaffold new platform integration setting, superseding former opengraph option ([`b0f31a0`](https://codeberg.org/simonrepp/faircamp/commit/b0f31a0db911cc88bec58afd1898d833d4f96a85))
- Link previews (formerly "opengraph") are now enabled by default
  * Scaffold new platform integration setting, superseding former opengraph option ([`b0f31a0`](https://codeberg.org/simonrepp/faircamp/commit/b0f31a0db911cc88bec58afd1898d833d4f96a85))

### Theming widget refinements

- Adapt the theming widget to support adaptive theming ([`8666f2c`](https://codeberg.org/simonrepp/faircamp/commit/8666f2c5646a6598759af14ecc1b616e09f9e7c3))

Faircamp's theming widget now temporarily stores your changes for each theme
and for dark/light mode separately, meaning that you can experiment with and
switch back and forth between different settings in dark/light mode and
across pages that already have a different theme according to the settings in
your manifest(s).

### The catalog is gone – long live the site and its catalogs!

- Introduce mutable manifest backend, prototype functional graphical editing ([`8fb4f97`](https://codeberg.org/simonrepp/faircamp/commit/8fb4f972ae1feaac986dc4b1c61466eb10ea0ee6))

In 1.x everything revolved around the "catalog", which represented the entirety of your site,
its global settings, as well as the homepage. In 2.0 this evolves in three ways:

Your faircamp site (in its entirety) is now simply called a "site", and with
it, the catalog directory became the site directory. The main rationale
behind this is 2.0's new flexibility: A Faircamp site can present arbitrary
content now (right on the homepage), down to just a single track! "Catalog"
would not describe this intended openness to different uses well anymore.

With catalog becoming site, the catalog.eno manifest became the site.eno
manifest, and it now solely contains global settings – those that represent
global metadata (title, url, etc.) and those that are inherited down to all
items and pages on your site (for instance a global theme, or settings that
should apply to all artist pages).

And that leaves one thing: Where did the catalog, as a homepage and overview
of all releases, go? The answer depends on your usecase:

If you only present a single track, a single release, or multiple releases of
a single artist on your site, your homepage can now simply be a track,
release or artist page.

If you present releases by multiple artists, Faircamp will automatically
create a (virtual) catalog page that it renders as homepage. If you want
a "physical" catalog (home)page that you can edit, you can simply create one
through a catalog directory and manifest – that is the new (old) catalog.eno
file, now always in its own directory though. And what's more, you can now
create multiple catalogs, and choose which one should be the homepage.

One last gotcha regarding the possibility for multiple catalogs: With the
inital 2.0 release, catalogs always present all (public) releases of the
site, and there isn't yet a possiblity to "filter" catalogs in order to
present a different selection of releases in each – this however is planned
for a future release.

### Introducing the new setting inheritance system

- Draft foundational architecture for 2.0 ([`7d1693b`](https://codeberg.org/simonrepp/faircamp/commit/7d1693ba27fc650ba479bfa74c77259d795886ec))
- Introduce mutable manifest backend, prototype functional graphical editing ([`8fb4f97`](https://codeberg.org/simonrepp/faircamp/commit/8fb4f972ae1feaac986dc4b1c61466eb10ea0ee6))

Faircamp 1.x (and 0.x before it) had partial, simple implementations of
settings inheritance. While these worked very well for most usecases, they
always came with one considerable gotcha – it was always either "this setting
is passed down no matter what", "this setting is not passed down at all" or
some bespoke inbetween logic to handle this in a special way on a
case-by-case basis (intransparent and hard to predict).

2.0 comes with a new inheritance model that uses types to establish clear
boundaries for inheritance. For instance: In the topmost site.eno manifest, a
setting must always be prefixed with a type (artist, catalog, multitrack, or
track) in order to be passed down. "artist.theme.mode: light" will enable the
light theme for all artists on the site. "multitrack.theme.mode: light" will
do the same for all multitrack releases on the site. If a setting should be set
across all types there is also the universal prefix (\*) – "\*.theme.mode: light"
will set the light theme across all pages on the site.

When we move to (e.g.) the settings (and manifest) of a multitrack release,
there are yet more aspects to discover: Within the multitrack settings we
can, but don't need to, use the "multitrack." prefix, because it is implied
through the context. "theme.mode: light" enables the light theme for the
multitrack, and so does "multitrack.theme.mode: light". However, in both
cases the setting is not passed down to the tracks within the multitrack
release – for this we would need to specify "track.theme.mode: light", which
on its own would only specify a default to be passed down to all tracks, but
not affect the theme of the multitrack release itself. The universal setting
"\*.theme.mode: light" would again be an option that allows us to specify both
"multitrack.theme.mode: light" and "track.theme.mode: light" in one declaration.

Although this new model requires a bit of initial familiarization, it squares
the circle, allowing to declare settings for either local-only use,
inheritance-only use, or both. With the additional type-based filtering it
further extends its practical use to previously unsupported applications.
And: A great amount of effort went into making this system intuitively
discoverable and usable through the graphical interface, which will
(if successful) mean that users of the graphical editor will hardly have to
think about the design of this (types, prefixing, etc.) and be able to just
make use of it.

### Extended nesting possibilities and the new default manifests

- Draft foundational architecture for 2.0 ([`7d1693b`](https://codeberg.org/simonrepp/faircamp/commit/7d1693ba27fc650ba479bfa74c77259d795886ec))
- Draft architecture and base implementation for graphical interface ([`6e2d48c`](https://codeberg.org/simonrepp/faircamp/commit/6e2d48c846b0790ad382d77c094babad2b2f3d1a))

Faircamp has always allowed you to group and organize almost everything in
your site directory in arbitrarily nested folder hierarchies. In 2.0 this
gets expanded in one more area: Track directories within a multitrack
directory can now also be deeply nested. Think for instance about a podcast
(multitrack) directory that contains (purely organizational) directories for
each season, which then contain the (track) directories for all episodes of
that season.

All of these purely organizational directories – which aren't themselves
artist, catalog, multitrack or track directories – can now also contain so
called [default manifests](https://faircamp.org/docs/2.0.0/reference/defaults/index.html#default-manifests).
As the name already gives away, these manifests have a single purpose: You
can specify any number of (artist, catalog, multitrack, track) default
settings in them, which are then passed down to all directories and
manifests nested below their directory.

### Track numbering refinements and new track number setting

- Make track numbers optional, add auto-ordering, published/updated in feeds ([`04e1d1f`](https://codeberg.org/simonrepp/faircamp/commit/04e1d1fea8b31300cc890e022876e803cbd99f23))
- Constrain track numbering setting to track defaults/options ([`8224d0f`](https://codeberg.org/simonrepp/faircamp/commit/8224d0f3322352759c62628b4ee96b4a39dc5295))

Track numbers are now optional data – if none are provided, none are displayed
on the site or included in the names of download files. Setting or overriding a track
number is now possible through the new
[track.number](https://faircamp.org/docs/2.0.0/reference/track/index.html#track.number)
setting. With the introduction of stand-alone tracks,
[track numbering](https://faircamp.org/docs/2.0.0/reference/track/index.html#track.numbering)
can now be configured down to the track-level.

### Programmatic access to the site tree

- Draft foundational architecture for 2.0 ([`7d1693b`](https://codeberg.org/simonrepp/faircamp/commit/7d1693ba27fc650ba479bfa74c77259d795886ec))
- Gracefully handle inaccessible or invalid site tree files ([`3722810`](https://codeberg.org/simonrepp/faircamp/commit/3722810c6cf6f1fb91b3dc0c15e9ce241449ee82))

2.0 introduces the --export-tree and --render-tree command line options.

With --export-tree you can instruct faircamp to output a JSON file that
contains the entirety of the preprocessed site data, including references to
all transcoded and prepared media files, ready for site generation.

With --render-tree you can point faircamp to a (previously exported) JSON tree
file, instructing it to generate the site based on the preprocessed site tree
stored in the file.

To learn more about this see the new
[Modding &amp; Hacking](https://faircamp.org/docs/2.0.0/guide/modding-and-hacking/index.html)
section in Faircamp's documentation. Please note that the availability and
format of this file is not considered stable at this point. While it's less
likely that large structural changes will occur, it is very likely that
implementation details will change. If you build on top of this and release
such tooling to the public it is highly recommend to label it as experimental
so people can make informed choices and not run into nasty surprises later
on. Thank you for considering this!

### Progress reporting

- Rewrite and improve hybrid (CLI/GUI) progress reporting
  * Draft foundational architecture for 2.0 ([`7d1693b`](https://codeberg.org/simonrepp/faircamp/commit/7d1693ba27fc650ba479bfa74c77259d795886ec))
  * Draft architecture and base implementation for graphical interface ([`6e2d48c`](https://codeberg.org/simonrepp/faircamp/commit/6e2d48c846b0790ad382d77c094babad2b2f3d1a))

### Robustness

- Detect and report artist name/alias collisions
  * Draft foundational architecture for 2.0 ([`7d1693b`](https://codeberg.org/simonrepp/faircamp/commit/7d1693ba27fc650ba479bfa74c77259d795886ec))
- Register tag reading failures (previously silently ignored and replaced with empty tags read)
  * Draft architecture and base implementation for graphical interface ([`6e2d48c`](https://codeberg.org/simonrepp/faircamp/commit/6e2d48c846b0790ad382d77c094babad2b2f3d1a))
- Propagate and gracefully handle io errors for cache, catalog, preprocessing and rendering
  * Draft architecture and base implementation for graphical interface ([`6e2d48c`](https://codeberg.org/simonrepp/faircamp/commit/6e2d48c846b0790ad382d77c094babad2b2f3d1a))

### Performance

Use concurrent processing

- Draft architecture and base implementation for graphical interface ([`6e2d48c`](https://codeberg.org/simonrepp/faircamp/commit/6e2d48c846b0790ad382d77c094babad2b2f3d1a))
- Isolate audio meta and waveform computation and only conditionally run when needed
  * Draft foundational architecture for 2.0 ([`7d1693b`](https://codeberg.org/simonrepp/faircamp/commit/7d1693ba27fc650ba479bfa74c77259d795886ec))
  * Draft architecture and base implementation for graphical interface ([`6e2d48c`](https://codeberg.org/simonrepp/faircamp/commit/6e2d48c846b0790ad382d77c094babad2b2f3d1a))

### Port auto-selection

- Faircamp's new default preview port is 3247 ("Dial 127.0.0.1:FAIR")
  * Switch to port auto-selection on two ranges, use default port 3247 (FAIR) ([`1183a8f`](https://codeberg.org/simonrepp/faircamp/commit/1183a8fcb908f021bafa5b8d8147024e25a6d24d))
- Faircamp now auto-selects its preview port from two different ranges (3247-3263, 8080-8096)
  * Switch to port auto-selection on two ranges, use default port 3247 (FAIR) ([`1183a8f`](https://codeberg.org/simonrepp/faircamp/commit/1183a8fcb908f021bafa5b8d8147024e25a6d24d))

### Translations

- Add welsh translations ([`973a4da`](https://codeberg.org/simonrepp/faircamp/commit/973a4da1711e885c041a68928150faaf81db6102)) ([Henry Young](https://catspawstudios.wales))
- Update Ukrainian translation before v2 beta ([`2adefee`](https://codeberg.org/simonrepp/faircamp/commit/2adefeeb7a957fc53178cca6232092bb8c2fae88)) ([Denys Nykula](https://libre.net.ua))
- Update danish translations ([`573a067`](https://codeberg.org/simonrepp/faircamp/commit/573a0674b35d9e344f628cd56456966f2697d82d)) (Jannis)
- Update french translations ([`dccec8f`](https://codeberg.org/simonrepp/faircamp/commit/dccec8fb5e8a5e44873cbf2d18d9f58b213b3961)) ([Jérémie Bertrand](https://laedit.net))
- Update lithuanian translations ([Vac](https://river.group.lt/@vac))
  * Update lithuanian translations ([`6643264`](https://codeberg.org/simonrepp/faircamp/commit/664326462e5aa0e7f394690c4bb3cf001799a333))
  * Update lithuanian translations ([`73b30a2`](https://codeberg.org/simonrepp/faircamp/commit/73b30a2a563190ebb217f0c5d58bbb39bb8260a7))
- Update catalan translations ([`93d4b46`](https://codeberg.org/simonrepp/faircamp/commit/93d4b467284bfa1353e7f30e80f883bee9cd7367)) ([Ayman Hamad](https://social.anartist.org/@aymanhamad))
- Update polish translations ([`23d323e`](https://codeberg.org/simonrepp/faircamp/commit/23d323e1e5af09c235fc20c599b825600e8879cf)) (luce)
- Update french translations ([`e7ded0e`](https://codeberg.org/simonrepp/faircamp/commit/e7ded0e27cff2a3c8b07bb0b12c7b2be8a190e2e)) ([Khawla A.G.](https://lingo.lol/@khawla))
- Update spanish translations ([`cc995c5`](https://codeberg.org/simonrepp/faircamp/commit/cc995c56eb655ae27d0052f525ffd8b51f0afe3e)) ([Eduardo Hernández Gil](https://www.casadeedu.com))
- Update turkish translations ([`579572b`](https://codeberg.org/simonrepp/faircamp/commit/579572be82d6e1d8be9043a354bd7eb655f6eef1)) ([atomkarinca](https://fe.disroot.org/users/atomkarinca))

### Image processing pipeline

- Drop libvips integration ([`5524266`](https://codeberg.org/simonrepp/faircamp/commit/55242669faa5423a1e97eaf2e0cc854a4aece1e7))

The image processing backend has been unified to use a pure rust solution
([image](https://github.com/image-rs/image)). For now this comes with a small
performance penalty (libvips is a bit faster) and small feature reduction
(HEIF is not yet not supported in the image crate), but it greatly eases
distribution and system compatibility for Faircamp, freeing up resources for
actual development. Furthermore, the functionality gap between libvips and
the image crate is likely going to close fast.

### Bugfixes

- Update supported image formats constant, dynamically construct format filters ([`9dbeb1f`](https://codeberg.org/simonrepp/faircamp/commit/9dbeb1fd2899fbfa432cb883b7e8395c5be1fb20)) (with [troschunk](https://mamamaci.online/@troschunk))
- Use case-insensitive matching for Vorbis header comment keys (with [Baggypants](https://codeberg.org/Baggypants), [dheadshot](https://codeberg.org/dheadshot))
  * Use case-insensitive matching for Vorbis header comment keys ([`0bebc71`](https://codeberg.org/simonrepp/faircamp/commit/0bebc71f47556bb7b0e14b914e8ee77c508d5eff))
  * Synchronize implementations of Ogg Vorbis style tag metadata processing ([`852c95e`](https://codeberg.org/simonrepp/faircamp/commit/852c95eaccdeee4d1a367509e4d1e70dd0dea7bb))
- Fall back to GET for failing HEAD requests during download code check ([`70d3ea1`](https://codeberg.org/simonrepp/faircamp/commit/70d3ea1075c45f99c06ff7bcc84e49287cf8043a)) (with [guesst](https://guesst.net))
- Fix patchy logic for determining varying track artists on a release ([`217b5a8`](https://codeberg.org/simonrepp/faircamp/commit/217b5a8926ed15f42a43c452663888675863bcb8)) (with [incognitothief](https://codeberg.org/incognitothief))
- Print detailed debug reports for hard_link_or_copy failure cases ([`53a49b8`](https://codeberg.org/simonrepp/faircamp/commit/53a49b826c4a9e17f041a6357f2fcd9b2f50c5ac))
- Prevent console window creation during ffmpeg system calls on Windows ([`6b4ccc7`](https://codeberg.org/simonrepp/faircamp/commit/6b4ccc79c8d840bec22fd1f5e5bc42f0eddf6381)) (with [John Townshend](https://jwt.quest))

### Misc

- Generated asset filenames are now length-constrained to prevent overflowing maximum platform path length limits
  * Draft foundational architecture for 2.0 ([`7d1693b`](https://codeberg.org/simonrepp/faircamp/commit/7d1693ba27fc650ba479bfa74c77259d795886ec))
- The faircamp website has moved to faircamp.org
  * Migrate to faircamp.org ([`41e9d03`](https://codeberg.org/simonrepp/faircamp/commit/41e9d03dc6c65c65704ebb11bd69e22a08cffc59))
- The desktop application is now the default build target
  * Share cli handling across desktop and cli edition, default to desktop builds ([`b9852b5`](https://codeberg.org/simonrepp/faircamp/commit/b9852b5a5cd7002905d6d58df160cef701785b6c))
- The desktop application splash screen image can be customized for own builds
  * Introduce custom splash build option, iterate on launcher layout ([`ec9e6d6`](https://codeberg.org/simonrepp/faircamp/commit/ec9e6d6b82784dc952a7201d267b706a2a400976))
- Print dynamically retrieved name of current executable in usage hints ([`267ab85`](https://codeberg.org/simonrepp/faircamp/commit/267ab853cc2ec777fad1293669c3f512990beb5c)) (with [lnicola](https://dend.ro))
- Differentiate between latest/stable version builds in build documentation ([`8cb4a9e`](https://codeberg.org/simonrepp/faircamp/commit/8cb4a9e1afe00fc5915e1825dd41d145cc51e91f)) (with [Wayne Myers](https://wayne.conniptions.org))
- Prelocate ffmpeg, parse/display version, report missing ffmpeg at runtime
  * Add use-bundled-ffmpeg/force-bundled-ffmpeg features for bundled distribution ([`ec4c734`](https://codeberg.org/simonrepp/faircamp/commit/ec4c7344338a15bf3f2a58f770b852cef24c29be))
- Add use-bundled-ffmpeg/force-bundled-ffmpeg features for bundled distribution
  * Add use-bundled-ffmpeg/force-bundled-ffmpeg features for bundled distribution ([`ec4c734`](https://codeberg.org/simonrepp/faircamp/commit/ec4c7344338a15bf3f2a58f770b852cef24c29be))
  * Add FAIRCAMP_BUNDLED_FFMPEG flag to build and package with bundled ffmpeg ([`2184a6b`](https://codeberg.org/simonrepp/faircamp/commit/2184a6ba2f7daf3bd2bb41a7b8df928f8e491b14))

### What had to be left behind

Faircamp was originally designed for command line use only, with the main
interface being the folders, files and manifests inside your site directory.
With 2.0 it became a hybrid system, supporting both the original filesystem
interaction model, as well as interaction through a graphical interface.

Both approaches bring advantages, but also impose specific constraints on how
the data model can be structured while still staying representable and
comprehensible in both media – there must always be a common denominator.

For a small subset of the original data model it unfortunately proved
unfeasible to establish that common denominator. They are:

[Shortcut definitions](https://faircamp.org/docs/latest/catalog-catalog-eno.html#artist)
of artists as they could be made in 1.x catalog and release manifests are not available in
2.0 anymore – they were incompatible with 2.0's consistent representation
of all objects as nodes in the filesystem. In 2.0 artists are now always represented as
directories with a manifest.

Artist manifests could previously live at the root of the site directory. In
2.0, they always need to be placed in their own directory. As with shortcut
definitions this allows a consistent representation of artists as stand-alone
filesystem nodes.

Releases (and their tracks) could previously be nested inside artists. Vice
versa, artists could previously be nested inside releases and their tracks as
well. 2.0 introduces a new settings inheritance system in which this kind of nesting
would have produced very complex, barely representable (let alone
understandable) relations between objects. To ensure usability of the system
for everyone (not just graph theoreticians) the data model has therefore been
flattened – artists and releases can now only be siblings.

Lastly, the --exclude &lt;PATTERN&gt; and --include &lt;PATTERN&gt; command line options were removed.
While these were not at odds with the new data model, they depart somewhat significantly
from Faircamp 2.0's general premise of being a hybrid system that is equally usable from
the desktop and command line alike, instead representing its own CLI-centric workflow.

## 1.7

Released on November 16, 2025

### Translations

- Add danish translations ([`1d858df`](https://codeberg.org/simonrepp/faircamp/commit/1d858df56f18a68f3fe8c33b54fe3f7a6b5fd039)) (with [Morten Mosgaard](https://mortenmosgaard.dk/))
- Review zh-hans-cn translations (with [Gewenxin Yu](https://transcendental-electroacoustic.xyz/))
  * Review zh-hans-cn translations ([`a2dbfa3`](https://codeberg.org/simonrepp/faircamp/commit/a2dbfa3a028629201606b67487218a0cfd2fbec0))
  * Tag simplified chinese (zh_hans_cn) translations as reviewed ([`b911212`](https://codeberg.org/simonrepp/faircamp/commit/b911212df3804808067c5d4eb0170f9a239da1f2))
- Update Ukrainian translation for 2025 ([`44aaacd`](https://codeberg.org/simonrepp/faircamp/commit/44aaacd90a93a47f1cadde833483eef2f24bcd18)) (with [Denys Nykula](https://libre.net.ua/))

### Browse/Search

- Auto-include artists with external pages in browse/search in label mode ([`ea292c7`](https://codeberg.org/simonrepp/faircamp/commit/ea292c74a69d3367bd732d0951f513543b23f2db)) (with [徒settoセット](https://setto.basspistol.com))
- Serialize to more compact js code when generating browser.js ([`92700bd`](https://codeberg.org/simonrepp/faircamp/commit/92700bd07dc105b879a80bc50987062452b5357c))

### Fixes

- Prevent "featuring" of support artists on release pages outside of label mode ([`633f30f`](https://codeberg.org/simonrepp/faircamp/commit/633f30fb3d3c533b24aa808a963c9b6dba5de58a))
- Correct recognized options hint for artist shorthand option key error ([`d934f25`](https://codeberg.org/simonrepp/faircamp/commit/d934f2510b720aa9a2d1d369286131660202daed))
- Catch git rev-parse executing but not succeeding when determining revision ([`07688a2`](https://codeberg.org/simonrepp/faircamp/commit/07688a22b6adb4a41c8ac4c43f0fd6ffd482ea33))

### Documentation

- Provide additional notes and pointers in the build document ([`c9aecf7`](https://codeberg.org/simonrepp/faircamp/commit/c9aecf785a7374b218074ca66d6ce3495dcd4e9b))
- Fix issue template typo, update OS versions in build documentation ([`15459c7`](https://codeberg.org/simonrepp/faircamp/commit/15459c79ba6e74e4b15f9725398dcaabc87cb2a4))

## 1.6

Released on August 30, 2025

### Introducing chinese translations

[Oliver Geer](https://oliver.geer.im) has put in a lot of effort to provide two first, complete
chinese translations of Faircamp, namely in Simplified/Mandarin/PRC Official Putonghua dialect (zh-hans-cn) and
Traditional/Mandarin/Taiwan dialect (zh-hant-tw).

Oliver is not a native speaker - "just" a very skilled and highly commited polyglot! -
so if you happen to be a native speaker and want to contribute on top of his efforts,
you are warmly invited to review and improve the translations on Faircamp's dedicated
[translation page](https://faircamp.org/translate)!

- Add Chinese (Simplified, Mandarin, Mainland China) ([`ace0702`](https://codeberg.org/simonrepp/faircamp/commit/ace070213f32e4232228a5986162c553ac7ca343))
- Add Chinese (Traditional, Mandarin, Taiwan) ([`20316d4`](https://codeberg.org/simonrepp/faircamp/commit/20316d4b22d2d3e55d032e3e074d66187b260caf))
- Clarify meaning of geographical codes in Chinese language codes ([`ad40894`](https://codeberg.org/simonrepp/faircamp/commit/ad40894f645ca4a0680e038a9254481278a62081))

### Important fix for embeds – Action Required (if you use them)

This release fixes a prominent padding issue with embeds, where (without manual css tweaks)
one could observe excessive padding above and especially below an embed.

Heads up though: As the main ingredient to fixing this lies in the embed
(iframe) code itself, you will need to first update the faircamp site, but
then also replace the already embedded code with the updated code that
faircamp now generates.

- Statically set embedded player height, shift background below timeline padding ([`114f2e2`](https://codeberg.org/simonrepp/faircamp/commit/114f2e22ce5f568afdb2251684efc2a0af8cb1b9))

### Improvements and fixes

- Move focus to playback button when a track/timecode link is followed in-page ([`5761231`](https://codeberg.org/simonrepp/faircamp/commit/57612314b2e6b27c3d60f18d6da2f33c397dcb76)) (with [jcx](https://codeberg.org/jcx))
- Pass through and link external artist pages in client-side browser script ([`101899d`](https://codeberg.org/simonrepp/faircamp/commit/101899dfe43e0b9bb30272ef07a3a48582cae7e4)) (with [徒settoセット](https://setto.basspistol.com/))
- Fine-tune vertical alignment of elements in docked and embedded player ([`665566d`](https://codeberg.org/simonrepp/faircamp/commit/665566d8a1eef47184e2ad7408b377e1182db1cc))

### Extended translations

- Add additional Dutch translations. ([`fb9b660`](https://codeberg.org/simonrepp/faircamp/commit/fb9b660ccf02863b93c78b18baad57600f284da8)) ([n3wjack](https://n3wjack.net))
- Update french translations (Élie Khalil)
  * Update french translations ([`f612876`](https://codeberg.org/simonrepp/faircamp/commit/f6128764f4124f8d965043a01a4cf79bbbc0702c))
  * Replace disallowed char in french subscribe permalink translation ([`3844066`](https://codeberg.org/simonrepp/faircamp/commit/3844066eb07dbfbf10468eaecb4c919ee1971f97))

### Manual improvements

- Update outdated documentation around download options ([`1f2c2ce`](https://codeberg.org/simonrepp/faircamp/commit/1f2c2ce20c01ec4d1a2fbb821287d73c12898566)) (with [n00q](https://n00q.net/))
- Let --deploy flag be more explicit about it's internals. ([徒settoセット](https://setto.basspistol.com/))
  * typo ([`88c9188`](https://codeberg.org/simonrepp/faircamp/commit/88c91888d003435c0396efe930afb215ac6081ec))
  * Let --deploy flag be more explicit about it's internals. ([`a9b4ee3`](https://codeberg.org/simonrepp/faircamp/commit/a9b4ee303ac66f0125ef701b37a7d9891d8aea29))

## 1.5

Released on July 30, 2025

### Support for anchor/id references in the link option

<video alt="A video showing how a generic link on a faircamp release page can now jump to an arbitrary section on the page, or even jump trigger playback of a specific track and timecode" autoplay controls loop muted playsinline src="https://faircamp.org/changes/1.5.0/links.mp4"></video>

The new anchor/id references in action

Before this release, the [link](https://faircamp.org/docs/latest/releases-release-eno.html#link) option only supported full urls like "https://example.com".
1.5 now supports "#some-id" style internal page references, either for linking to anchors that you manually place in your [more](https://faircamp.org/docs/latest/releases-release-eno.html#more)
section, or for using faircamp's [timecode/track linking](https://faircamp.org/docs/latest/linking-to-timecodes-tracks.html) directly from the link option.

![A screenshot of the markup in the release.eno manifest that sets up what was shown in the video earlier, with three sections pointed out specifically:  link: label = Lyrics url = #lyrics  link: label = Jump to 0:20 in track 3  url = #track=3&time=20s  <a id="lyrics"></a> ## Lyrics  This release has no lyrics at all, but just for the sake of demonstration ...  Roses are red Violets are blue A great lyricist Slumbers in you](https://faircamp.org/changes/1.5.0/links.png)

The markup inside a release.eno manifest used for the demo above

- Extend link option to support #id-based in-page references, improve errors ([1b020c5](https://codeberg.org/simonrepp/faircamp/commit/1b020c52383682d8de2abe7006ff4f74c573dbe6))

### Fixes

- Add missing hand-over of track cover path to track transcoding routine ([ef8cd4b](https://codeberg.org/simonrepp/faircamp/commit/ef8cd4b8ca34268113bc01a8a1a586a0cef06c96)) (with [jcx](https://codeberg.org/jcx))
- Remove duplicate extension suffixes for default png favicon assets ([2ec9570](https://codeberg.org/simonrepp/faircamp/commit/2ec95700fdf1227a1668281b78e08b2ecae30129)) (with [keef](https://key13.uk))
- Safely handle unexpected protocols in link urls (with [Sandro Santilli](https://strk.kbt.io))
  * Safely handle unexpected protocols in link urls ([5531555](https://codeberg.org/simonrepp/faircamp/commit/55315550c3bb6f9904be76b4efe8bd422463f800))
  * Resolve dead code warning after recent link url processing fix ([2c29bed](https://codeberg.org/simonrepp/faircamp/commit/2c29bedad4e0bf3066ef2a9e23972f682bbe0d2c))


### Translations

- Add finnish translations ([814cb2b](https://codeberg.org/simonrepp/faircamp/commit/814cb2b0ee2b36b96cd1b95b0f30ad671852ff21)) ([Kari Smolander](https://karismolander.net/))
- Update italian translations ([b244919](https://codeberg.org/simonrepp/faircamp/commit/b244919a765587c56a60e2ddffaf2e87a78d67f3)) ([Tommaso Croce](https://mastodon.uno/@toctoc))
- Update Spanish translations
  * Update Spanish translations ([8f1e36a](https://codeberg.org/simonrepp/faircamp/commit/8f1e36a5aba310b7e5690c3f4c721fd121d61ee6)) [Oliver Geer](https://oliver.geer.im)
  * Drop meanwhile removed fixed_price translation in spanish translations ([42bd28a](https://codeberg.org/simonrepp/faircamp/commit/42bd28a00e700da55fdc632f39b8b34e01bb9a39))
- Update turkish translations ([a81c050](https://codeberg.org/simonrepp/faircamp/commit/a81c0506418f9dbc14e6c6c6de9233de141705ad)) ([atomkarinca](https://fe.disroot.org/users/atomkarinca))
- Update lithuanian translations ([52d4f70](https://codeberg.org/simonrepp/faircamp/commit/52d4f70f9411614031d6a74116aca1ed856275d0)) ([Vac](https://river.group.lt/@vac))

## 1.4.2 (2025-06-16)

- Add lockfile change missing in the 1.4.1 release (0ae1b54)

## 1.4.1 (2025-06-16)

- Prevent mute shortcut handler from capturing 'm' keypresses in text/search inputs (ecde3c1)
- Simplify "fixed price" to "price", shorten german translation for "continue" (92d1304)
- Account for minor file size difference in favicon static import on windows (d2cb916)

## 1.4 (2025-04-22)

### Custom assets and metadata

- Introduce site_assets and site_metadata options for site-wide custom assets/metadata (023996f)

### Misc

- Extend roman numeral range from 40 to 3999 using modern subtractive notation (a2adfd3)
- Rename optional FAIRCAMP_PKG_VERSION build parameter to FAIRCAMP_VERSION (e3f1e1c)
- Add css minification in minify feature (023996f)

### Fixes

- Work around browsers with missing Media Session API support (Sunny, 06c5291)
- Fix incorrect url construction in browse/search when clean urls are disabled (f0dcf39)
- Double-escape html-like plain text in generic rss, escape names in podcast rss (2cd6544)
- Escape names and replace accidental summary tag with subtitle tag in atom feed (eb052ad)
- Prevent scrolling during playback speed button mouse wheel interaction (4e660e2)

## 1.3 (2025-04-10)

### Podcast RSS, Atom, extended feeds

- Introduce Podcast RSS and Atom feeds (e2d67f1)
- Expand feed(s) with generator info, channel image description, height and width (a182fe9)

### New and improved player controls

- Introduce playback speed controls (7c7001c)
- Introduce custom volume slider, extend keyboard interaction, improve usability (e9578b0, 57e3880, b87137a, 6be02f2)
- Fall back to mute/unmute functionality in browsers with read-only volume (limitation on apple devices) (f4c81a4)

### Linking to timecodes/tracks

- Support linking to timecodes/tracks from external pages (jump/seek on page load) (6b0d7e2)
- Support linking to timecodes/tracks on release/track pages themselves (jump/seek at runtime) (c422f73)

### Improved procedural covers

- Switch to optimized, raster-based procedural cover images (37df168)
- Extend cache invalidation to procedural covers (9ca7a17)
- Implement experimental block pattern cover generator (cc51758)

### Misc

- Implement artist images in search, extend cache invalidation (e5b3ec7)
- Add --preview-ip flag (Sandro Santilli, dca0365)
- Add generator meta to pages, include git revision with detailed version output (5e91eb9)
- Introduce compile-time minification of javascript assets as opt-in build feature (6400a67, b77d492)
- Remove embed iframe border (7265814)
- Remove release date year display while still officially sort-only (5c3c00f)
- Remove redundant textual descriptions for copy icons (179cb7e)

### Fixes

- Differentiate release and track price when assembling download access data (ed562d6)
- Prevent playback of multiple tracks after foregrounding the browser (bug on apple devices) (425390a, 7265814)
- Fix linebreaks between marker and paragraph inside bullet points (4036d20)

### Translations

- Add portuguese (european) translations (N4ta, 3f94b4f, 6d7a6cb)
- Update catalan translations (Elx Cat, 7fbdd42)
- Update lithuanian translations (Vac, 5970352)
- Update spanish translations (Patricio Maripani, b7d50fd)
- Update swedish translations (Patrik Wallström, 4f8e7e8)

## 1.2 (2025-02-11)

- Introduce track directories, manifests and new discrete release/track options (c3662b5, 85fddde)
- Hide volume controls when volume is read-only (primarily for browsers on iOS) (5aedf10)
- Escape all relevant content in opengraph metadata (ceae35f)
- Add catalan translations (Elx Cat, 5d361c2)
- Update polish translations (janinainfa, 3f463fc)
- Update italian translations (Tommaso Croce, ad1ad9f)

## 1.1.1 (2025-01-09)

- Update french translations (Élie Khalil, 1173b6b)
- Open release embed track links in parent context (Sunny, 65128dc)
- Fix critical artist M3U playlist generation issue (Sunny, 3336f57)
- Fix release embed track links (Sunny, 5aa03e3)

## 1.1 (2025-01-07)

### New functionality

- Introduce opt-in opengraph metadata provision (159e717)
- Implement M3U playlists for artists (2ed079c)
- Implement tags option in catalog and artist manifests (4782110)
- Return exit code for failure/success on process termination (f018070)

### Bugfixes

- Fix more_label assignment in the catalog manifest (92f2005)
- Add missing ffmpeg qscale arguments for MP3 V5/V7 audio format encoding (a4a8409)
- Fix decoding of opus files originally encoded from non-native sample rates (8fae371)
- Fix oklch computation glitch at 100% background alpha in theming widget (a2572c2)

### Translations

- Add Japanese translations (naskya, e989fe1)
- Update swedish translations (Filip, cc0dc7e)
- Update norwegian translations (Mathias, d80e5a6)

## 1.0 (2024-12-26)

### Manifests

- Switch to dedicated artist.eno, catalog.eno and release.eno manifests, overhaul error handling (df6454a)
- Switch to case-sensitive matching when comparing/associating artists by name (34651bc)
- Switch to theme options as a field inside the artist/catalog/release manifests (638dc1a)
- Extend downloads customizability, move options into artist/catalog/release manifests (5529c60, eb30ac5, e5f38e7, e348c4d)
- Extend artist customizability, generalize and reorganize manifest code/options (71b040a, 77d2cc3)
- Introduce artist shortcut and external pages, rename original artists field (4fbcbbe, 67aa339)
- Implement synopsis on artist, document missing options for artist.eno (166895e)
- Rename 'text' option to 'more', improve/extend its documentation and examples (a71471b)
- Provide a short-hand link option, improve/extend link documentation to artists (c228e88)
- Support track_numbering option at the catalog level as well (17439a2)

### Terminal usability

- Always abort builds on error, allow forced override with --ignore-errors flag (0a85676)
- List all options supported by the manifest when an unsupported option is found (fcb9668)
- Provide interactive error guidance for migrating from obsolete options (271a2e5, c1dc284, d608c60, f112865)
- Provide explicit help message for handling an artist with varying spelling (140200b)
- Provide a hint for shutting down the preview server (cf5b8a8)
- Refine faircamp termination/progress hint (5e034ac)
- Print relative path (in catalog) when informing about decoding operations (feddff8)
- Adaptively format build time metric in milliseconds, seconds or minutes (d1ef0b7)
- Minor readability tweaks in misc manifest error messages (97c18ee)

### Layout

- Introduce global footer and configurable faircamp signature (9435de4)
- Compact the layout further, implement responsive/sticky footer behavior (c7eb3a5, 52e33be)

### Misc

- Change M3U playlists to be opt-in (f7db4d7)
- Change the default track numbering style to arabic-dotted (e112267)
- Build catalog/release descriptions for RSS feed from synopsis fields first (cede9fe)
- Update lithuanian translations (Vac, 43f91f1, db143c4)
- Improve debug feature output (2647f9a)

### Manual

- Add label example in manual, improve artist example titles and intros (96c9eaf)
- Introduce cross-links, options overview and extend content on reference pages (161ab10)
- Document --debug option (b5c84ce)
- Revisit manual background shades (6a42c01)
- Reorder and structure shuffled docs around copy_link, date and track sorting (9a4e4eb)
- Remove redundant manual instructions for rel="me" link placement (39f96ca)

### Bugfixes

- Ensure mutually exclusive artist assignment to catalog's main/support artists (6a860ba)
- Ensure mutually exclusive artist assignment to release's main/support artists (9aa9bd5)
- Fix printing of unsupported color codes in windows command prompt (514c30b)

### Build integrity

- Pin pacmog crate dependency to an exact version (4fba9ee)
- Pin libvips crate dependency to an exact version (281c447)
- Mirror version in translations subcrate to work around build/tooling issues (f9904d2)

## 0.23.0 (2024-12-07)

- Implement hybrid ltr/rtl layouting and better space usage for docked and embedded players (8f8b3c4, 0198081)
- Communicate muted state through the volume icon, remove dimmed volume hint (242e289)
- Provide a way to skip to main content in keyboard-based navigation (fd72feb)
- Add accessible labels to all focusable playback position and volume sliders (0a99254)
- Improve responsive behavior, extend direction-agnostic spacing, drop stale css (c93e14c)
- Focus browse/search modal when it is open and we regain focus on the page (b777dbd)
- Fix dynamic restoration of keyboard interaction on track playback buttons (6578a2e)
- Improve input placeholder text readability (f927e8c)
- Fix focus/hover style conflicts on track titles (b7728ec)
- Fix track playback button icons being obscured by cover placeholder (cdab466)
- Use more broadly supported ID3v2.3 tags when transcoding to MP3 (Andy Berdan, c3a3752)
- Allow arbitrary font-weights for custom fonts (thurti, d7efd8d)
- Update bundled Barlow font, use tabular numbers for dynamic track time display (thurti, James Fenn, 501083d)
- Add russian translations (wileyfoxyx, ef7f45e, a852932)
- Update italian translations (Tommaso Croce, efe02fa)
- Update lithuanian translations (Vac, b2e4547)

## 0.22.1 (2024-11-24)

- Fix critical build issue related to accidental commit of a subcrate versioning change (31a4b0f)

## 0.22.0 (2024-11-24)

- Reimplement handling of disabled js for player, browser and copy link buttons (099272c)
- Reimplement handling of disabled js for purchase/unlock flows (f04687f)
- Implement handling of disabled js for embeds (7639162)
- Expand "more" section to full width on narrow viewports (bfef577)
- Map support artists also when main artists are explicitly set (91c5f26)

## 0.21.0 (2024-11-18)

- Introduce configurable M3U playlist option for the entire catalog (0cebc42)
- Add hash-based cache invalidation for all linked assets and images (041cf4f, 482f9ba)
- Allow navigating to browse/search items by clicking their thumbnails (29ffa6e)
- Fix browse/search overlay closing too easily when focus is lost (375f8c5)
- Fix linking to non-existent artist pages when releases have varying but non-featured artists (1562d64)
- Left-align list markers inside margin, use disc or square style based on theme (aeffbf5)
- Update dutch translations (n3wjack, 1101b94, f5e3beb)
- Update french translations (sknob, 1511536)
- Update italian translations (Tommaso Croce, b510376)
- Update lithuanian translations (Vac, 3cff359)

## 0.20.1 (2024-11-14)

- Exclude featured but unlisted artists from browsing/searching (b298804)

## 0.20.0 (2024-11-14)

- Introduce global browse/search feature (23b7c68, 061391c)
- Introduce external downloads (9f17493)
- Implement catalog/release manifest option for enabling/disabling M3U playlists (c3f76fd)
- Merge custom payment options into payment_text option (dd04650)
- Link and render "more" sections only when extended content is present (0f42bcf)
- Restore missing border-radius declarations for round_corners theme option (ef2a4f3)
- Fix layout regressions and improve readability for single file downloads (ef88fff)
- Add lithuanian translations (Vac, abe8d67)
- Add serbian (cyrillic and latin) translations (DURAD, 022ef22, d2eb3b7)
- Extend/improve french, italian, turkish and spanish translations (sknob, Tommaso Croce, atomkarinca, c67c399, 762bab0, fc573a0)
- Resolve subtle issues around hardcoded left/right spacing in RTL layouts (d354f50)
- Display advanced theming spectrum/swatch widget by default (4f5a56b)
- Prevent seeking during left/right arrow key interaction with the volume slider (4094c1a)
- Differentiate page titles for release download/embed/purchase/unlock pages (befae3f)
- Differentiate track title styles between release and track page (dbe0ee6)
- Escape html in synopsis fields (d5dd67f)
- Use a single, generic iframe title for both release and track embeds (7b4dbfc)
- Semantically tag reprise headers, emphasize artist links on release page (3c64737)
- Accessibly label invisible close button and fix background for cover overlay (8cd9a3b)
- Reimplement cover overlay as modal dialog with href fallback for disabled js (9dfef6b)
- Accessibly announce playback position using localized, written out format (25b88d9)
- Hide images from screenreaders where left undescribed by site operator (d33a7bb)
- Announce open/closed status of docked player to screenreaders (ed70730)
- Visually indicate player seekbar keyboard focus, strengthen hover emphasis (76340ef)
- Explicitly style visible focus on titles in track list (8941f3d)
- Scroll elements into view from below docked player when focused with keyboard (e619b9f)
- Provide textual playback position slider context label for screenreaders (ee2cf6e)
- Treat tiny cover images as decorative elements with limited interactivity (85f7a01)
- Increase internal spacing and tall playback button variant in track list (b337935)
- Correct price input pattern to allow any number of decimal places (fd90d67)
- Explicitly style visible focus on catalog/release title in header (ae52b9d)
- Provide textual volume slider context label for screenreaders (e4ebfde)
- Dynamically toggle textual mute/unmute label for volume button at runtime (817d446)
- Apply blur/darkening to docked player backdrop (529cff2)

## 0.19.0 (2024-10-30)

- Introduce M3U playlists for releases (b5ecf9f)
- Introduce link fields for catalog and releases (dab361e)
- Introduce label overrides for catalog/release level "More" links (2d3cee4, f16763d)
- Redesign track lists, visually reconnect them to release/track headers (406d1ff, f5156b6)
- Move Download/Embed/Copy-Link buttons and links above the fold, further compact pages, drop Releases/Tracks buttons (3246a18)
- Refine alignment and adaptive, responsive behavior for page header elements (c4ab209)
- Split site scripts into clipboard and player scripts and load them on demand (4e8b39f, 27ccc62)
- Underline links in custom payment texts, remove deprecated/undocumented liberapay option (2cfe1b7)
- Add Ukrainian translations (Denys Nykula, 4341dcf)
- Localize volume button label (7409bbe)
- Remove scroll hints (6c419f7)
- Visually widen download icon (5b682f5)

## 0.18.1 (2024-10-22)

- Unbreak theming widget scripting after ESM import changes (52f3e24)
- Fix missing alpha in overlay colors during interactive theming (81c4fda)

## 0.18.0 (2024-10-21)

- Rewrite and complete embed implementation (d856595, 6979d4a, 63c74b3, ac74250)
- Transform external inline/auto links in markdown texts to open in new tabs (96a569d)
- Implement experimental initial track override parameter for release player (7a1e6ff)
- Revert inclusion of scripts as ESM to restore direct viewing from disk (df415b0)
- Dynamically translate listen/pause button label at runtime (3f67db8)
- Fix accidental linking to non-existent download/purchase/unlock track sub-pages (c1d9e18)
- Enforce paragraph width and remove experimental stats rendering on artist pages (b5b103b)
- Fix links in the RSS feed not following --no-clean-urls setting (94b873f)
- Refine italian translations (Tommaso Croce, 548b03c)

## 0.17.0 (2024-10-09)

- Introduce support for writing embedded cover images for flac and mp3 (45f6881)
- Reduce layout spacing, making consecutive sections come out above the fold again (3fbbab8)
- Augment three-dot button with a textual "More" label (4ce85b0)
- Bring back a simplified breadcrumb navigation for release sub-pages (d7f53a8)
- Resolve usability friction between docked player and overlaid iOS OS interface elements (e299fc1)
- Fix stand-alone track page links not following --no-clean-urls setting (598a05a)
- Prevent payment confirmation toggle being filled out by autocomplete (1c1de89)
- Restore occasionally missing button styles after theme redesign (f5865f0)

## 0.16.1 (2024-10-06)

- Add italian translations (Tommaso Croce, 9502586)
- Fix title not being displayed in the docked player on track pages (2919dc4)
- Fix listen button toggling playback only for the first track on release pages (2edf0f2)

## 0.16.0 (2024-10-03)

- Read dynamic_range option from manifests (64253fc)
- Add Turkish translation (atomkarinca, ee4e130)
- Add Swedish translation (Miró Allard, 208db36)
- Announce aria-valuetext on docked player timeline, improve keyboard control (3cbc01b)
- Add debug option with basic debug info printing implementation (2447627)
- Automatically display varying track artists in track list and docked player (718d0cf)
- Enable smooth scrolling only when there is no preference for reduced motion (2666b31)
- Overhaul embed choices page layout, fix cover size in compact release widget (03249c4)
- Automatically rename extras whose name collides with cover or track filenames (5eec1be)
- Introduce dynamic range based fluid theming, extend/rewrite theming widget (7e3d469)
- Switch entirely to base/accent theming system (b6a5b91)
- Refine docked player featureset, design and layout, link titles to track pages (8f763dc)
- Adaptively truncate long artist listings, linking to full list (dab66ff)
- Introduce page-based layout, iterate on theme rewrite, extend docked player (db00518, 462cb4b)
- Add dotted and non-padded track numbering options (bccf6b8)
- Render an entirely waveform-less, compact layout when waveforms are disabled (0951d6a)
- Skip empty and undecodable input audio files, printing relevant errors (95192c1)
- Improve docked player timeline readability/visibility (c1af5dc)
- Add accessible value description and fine-grained key control to volume slider (ba953a8)
- Indicate disabled state for previous/next track buttons in docked player (a2ea77e)
- Port docked player and layout changes from release to track pages (3b22f06)
- Remove experimental active waveform rendering, clean up after layout changes (5d86ab9)
- Generate theme styles for artists with own pages (8b3c9a7)
- Iterate on volume control design and interaction, simplify volume abstraction (d9d471f)
- Introduce docked player, iterate on release page layout and usability (efad8df)
- Introduce custom styling for dividers and lists in markdown texts (b044f02)
- Flesh out volume control design and interaction (3ab89ea)
- Remove breadcrumbs in header (1871fb5)
- Ensure computed source metadata is persisted to cache right after computation (c25c6cd)
- Recognize and reject unsupported aac/m4a audio file extensions in the catalog (40b2ff7)
- Fix opus sample count computation (e9aa120)
- Generalize tag extraction patterns for alac, flac and opus (01f273d)
- Generalize id3 patch and tag extraction, support multiple artist tags in id3 (ed82dcb)
- Scaffold backend implementation for volume control (c2affc5)
- Communicate intermittent buffering and improve state robustness in player (bcf0b76)
- Fix playback key handler overriding keyboard access to copy track link button (f6bcef0)
- Simplify breadcrumb hrefs for current page, fix track parent breadcrumb href (b41b4db)
- Conditionally hide big play button on small viewports (99e0a4b)
- Work around delayed execution of pause event when switching tracks (9d3b942)
- Implement copying links to tracks, hide redundant copy icons for screenreaders (f6910d5)
- Replace obsolete/misassigned "share" label with "external link" (92d48a6)
- Fix touch interaction with additional track options in chromium based browsers (da338ba)
- Support media key shortcuts, allow seek updates while loading, refactor player (51907a9)
- Bypass direct waveform input interaction to fix clicking and seeking glitches (d7545ac)
- Account for float inaccuracies in chromium in audio/seek time comparison (256c06b)
- Introduce seamless morphing from pause icon to new loading animation (94159d6)
- Fix cache optimization messages looking confusing/broken (366120a)
- Move cache optimization option into catalog manifest section (53d27f6)
- Move streaming quality option into catalog/release manifest sections (20af519)
- Ensure sufficient preloading when directly playing a track from a seek offset (0ba880d)
- Iterate on player accessability/usability, link to track pages (4dec4ed)
- Move language option to catalog manifest section (f760d43)
- Move embedding option to catalog/release, require catalog options at root (5d10bc9)
- Enable keyboard control and accessible readout of the player waveform element (4b0c05f)
- Implement proof of concept for dedicated artist directories/manifests (1f19b90)

## 0.15.1 (2024-07-17)

- Ensure that tags are correctly copied/written by ffmpeg for any possible source/target format combination (7127c61)
- Update outdated tag configuration hints for manifest field deprecations/errors (724eebb)

## 0.15.0 (2024-07-04)

- Apply round corners to home/artist images when shown detached (b87802d)
- Underline links in catalog and release texts (f4b542f)
- Switch from two-click "Share" button and overlay to direct "Copy link" button (7e9277f, c44a8ed)
- Introduce granular tag rewriting control (per tag), support explicit copy/remove for embedded images (90ca77a)
- Support disabling the share button at the catalog and release level (3e3aaab)
- Introduce new cache architecture (01c9ad8)
- Introduce type-based cache data versioning, improve cache corruption handling (383e203)
- Support disabling the RSS feed (10c1ebb)
- Fix redundant optimization/reporting of cached assets (71b670a)
- Derive cache manifest filenames by hashing (97c2d08)
- Switch to inline svg icons with translated descriptions (0c84d7f, f4e4fb8)
- Introduce theme customizations at release level (64d9f39, 16461b0, d2e09ee, 88478a8, fc13569)
- Automatically derive track number and title from filename, based on heuristics (9ca7604)
- Visually indicate unlisted release pages, do not display unlisted releases on unlisted artist pages (94d1c68)
- Ensure trailing slashes in urls when serving directories in preview (04bf953)
- Introduce compliance with REUSE (832d26a)
- Fix client-side time formatting for tracks longer than an hour (0e0dc9e)

## 0.14.0 (2024-04-11)

- Disallow crawling/indexing on unlisted and auxiliary pages (91a64e6)
- Introduce unlisted releases (683b11d)
- Avoid layout shifts through image and font changes during loading (James Fenn, 29c521a, e91609d)
- Constrain fullscreen cover image display size to intrinsic image dimensions (a2fc546)
- Resolve panic in image crate 24.9+ when attempting to save rgba8 to JPEG (d532111)
- Optimize image resizing (re-use decoded images, determine resize by overshoot) (c347d6c)
- Introduce disable_waveforms option (4743423, 9f07fd1)
- Fix out of bounds sampling error in client-side waveform computation (6bc77ad)
- Determine text direction automatically, disable writing_direction option (3ba13e0)
- Update all dependencies to latest (4b861a9, 0b85f94)
- Interpolate translated permalinks, fix unsafe permalinks (1e5710c)
- Add translations for polish (Damian Szetela, 4a7a928)
- Alphabetically sort featured artists on homepage in label mode (d9821df)

## 0.13.0 (2024-02-16)

- Introduce support for alac as input format (234b345)
- Released round_corners theme option (c91d048)
- Prevent edge case panic when all release tracks are in an unsupported format (5c51a6b)
- Include artists in feed item title, release text as optional item description (b464a73)
- Automate feed image generation, deprecate/skip manual feed_image option (26023be)
- Let release text fully show or peek out from under the fold if there is space (fb715ea)
- Avoid track transcoding when only archive is needed and already available (c6a14b1)
- Ensure waveform rendering is only conditionally run on release pages (ee173a6)
- Fix track waveform width determination at transitional viewport widths (1f72a82)
- Pull in enolib patch fixing missing line breaks in manual (8fa4905)

## 0.12.0 (2024-01-26)

- Make the disable_relative_waveforms theme option public (5e00ddf)
- Update eno parser, removing field/attribute/item continuations (b2a4201)
- Fix iOS background image scaling (James Fenn, 344a87c)
- Fix critical edge case in which certain browser extensions can break client-side js (0c5f54a)
- Enforce configured price range in "name your price" flow, skip payment step for 0 amount (2dba5e4)
- Add locale lang attribute to html tags (James Fenn, 0094959)

## 0.11.0 (2023-12-02)

- Support disabling the favicon altogether (e2983bd)
- Encode filenames of archives, tracks and extras in href/src attributes (a333b57)
- Add translations for norwegian bokmaal (Harald Eilertsen, c84262d)
- Introduce markdown to plaintext rendering and html escapes for feed content (cb9f540)

## 0.10.1 (2023-11-10)

- Revert release date as rss item pubDate for further consideration (d006bd9)
- Include error message on ffmpeg process failing to execute (c6c8e83)
- Drop unused color-cover styles and variables (8785c9a)

## 0.10.0 (2023-11-10)

- Augment permalink conflict errors with release directory paths (9d376b1)
- Expose release date as item pubDate in rss feed (Default Media Transmitter, a2d8c5f)
- Support transcoding to ALAC format (Deborah Pickett, ee8b435)
- Introduce custom ico/png favicon support (87590a2)
- Disable embedding by default (until fully implemented) (6d8b12d)
- Handle total track count component when parsing track number tags (bb1dde1)
- Disregard case in cover selection heuristic (121551d)
- Patch upstream slash parsing issue for ID3v2.2/2.3 tagged files (c25acad)

## 0.9.2 (2023-11-04)

- Update enolib, pulling in a critical unicode char width parsing fix (57c3f81)

## 0.9.1 (2023-11-01)

- Prevent cover image from being included in release archive twice (5c9b109)

## 0.9.0 (2023-11-01)

- Improved french translation (Florian Antoine, 4ad9d87)
- Support aif/aifc extensions for input audio files (f0293d7)
- Sort release tracks alphabetically if there is no track number metadata (2be5e50)
- Use clearer "0 or more" placeholder for the "Name your price" form (fb92afc)
- Set track number metadata during transcoding when rewrite_tags is active (c0bb3c2)
- Introduce extra material (artwork, liner notes, etc.) for releases (09410d7)
- Introduce optional single file downloads, redesign downloads page (778c2d2)
- Add dutch locale (9f60b20)

## 0.8.0 (2023-10-13)

First versioned release
