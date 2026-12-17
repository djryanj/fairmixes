import { writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { makeCatalog, removeDir, subdir, tone } from '../lib/fixtures.mjs';
import { buildSite, createOutVolume, removeVolume, startWeb, waitForWeb } from '../lib/site.mjs';

// One real site for the whole run, built by the real builder image and served by the real web
// image: two 60 s mixes (short enough that resume must ignore them) and a 15-minute one (long
// enough that it must not).
export default async function globalSetup() {
  const catalog = makeCatalog();
  const volume = createOutVolume();
  tone(catalog, 'Alpha Mix.mp3', { seconds: 60, title: 'Alpha' });
  tone(catalog, 'Beta Mix.mp3', { seconds: 60, title: 'Beta' });
  tone(catalog, 'Long Mix.mp3', { seconds: 900, title: 'Long' });
  // Streamed as the .m4a it is, which only a browser with AAC can play (see the chrome project).
  const aac = subdir(catalog, 'Aac Original');
  tone(aac, 'Aac Original.m4a', { seconds: 60, title: 'Aac' });
  writeFileSync(join(aac, 'track.eno'), 'permalink: aac-original\nstreaming_quality: original\n');
  const built = buildSite({ catalog, volume });
  if (built.code !== 0) throw new Error(built.stdout + built.stderr);

  const web = startWeb(volume);
  await waitForWeb(web.url);
  process.env.FAIRMIXES_URL = web.url;
  process.env.FAIRMIXES_WEB = web.name;

  return () => {
    web.stop();
    removeDir(catalog);
    removeVolume(volume);
  };
}
