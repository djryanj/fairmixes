<!--
    SPDX-FileCopyrightText: 2024-2026 Simon Repp
    SPDX-License-Identifier: CC0-1.0
-->

# Label site

A fictional label called *Gemeindebau Records* with multiple artists, all with
different info, options and download methods configured.

This is how their site directory looks like:

```folder_example
Gemeindebau Records Web/ -- Site
    site.eno
    Homepage/ -- Catalog
        catalog.eno
        gemeindebau.png
    Mitzi MC/
        Artist Page/ -- Artist
            artist.eno
        GAFAM WTF OIDA/ -- Track
            track.eno
            oida.png
            oida.wav
    DJ Ferdl Sedlaček/
        Artist Page/ -- Artist
            artist.eno
        Hauptsache Italien Sampler/ -- Track
            track.eno
            Hauptsache Italien.png
            Hauptsache Italien.wav
        Caorle Split EP/ -- Track
            track.eno
            Caorle.png
            Caorle.wav
    J.J. (Jacqueline & Jessica)/
        ...
    ...
```

## Gemeindebau Records Web (Site)

```eno
title: Gemeindebau Records
base_url: https://example.com
language: de

*.theme.mode: light
```

## Homepage (Catalog)

```eno
title: Gemeindebau Records

image: gemeindebau.png
image_description: Die Crew beim Sandkasten, mit Jogginghosen und Baseballcaps

-- synopsis
Hereinspaziert, Hereinspaziert! Gemeindebau Records ist ein leiwandes Label
mit freshen Artists aus dem Herzen des sozialen Wiener Wohnbaus.
-- synopsis
```

## Mitzi MC/Artist Page (Artist)

```eno
name: Mitzi MC
permalink: mitzi-mc

links:
- Mitzi Merchandise https://example.com/
- Website https://example.com/
```

## GAFAM WTF OIDA (Track)

```eno
permalink: gafam-wtf-oida
download_formats:
- flac

cover: oida.png
cover_description: Das Wort "Oida", mit bunter Kreide auf den Gehsteig gekritzelt
```

## DJ Ferdl Sedlaček/Artist Page (Artist)

```eno
name: DJ Ferdl Sedlaček
permalink: dj-ferdl-sedlacek

-- synopsis
Beste Samples, Feinste Cuts, einfach der Ferdl!
-- synopsis
```

## Hauptsache Italien Sampler (Track)

```eno
permalink: hauptsache-italien-sampler
tags: copy

download_access: paycurtain

download_formats:
- opus
- mp3

price: EUR 0+

-- payment_info
Der Ferdl ist ein bescheidener Typ, braucht nicht viel im Leben,
aber wenn's mehr Ferdl-Releases vom Feinsten geben soll, schickt's
ihm euren finanziellen Support über [PayPal](https://...)!
-- payment_info

cover: Hauptsache Italien.png
cover_description: "Hauptsache Italien" in riesiger Schrift und Retrofarbpalette
```

## Caorle Split EP (Track)

```eno
permalink: caorle-split-ep

download_access: external

download_links:
- https://...
- https://...

cover: Caorle.png
cover_description: Schwarz-Weiß-Foto vom Strand einer italienischen Küstenstadt
```
