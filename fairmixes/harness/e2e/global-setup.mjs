import { makeCatalog, removeDir, tone } from '../lib/fixtures.mjs';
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
  const built = buildSite({ catalog, volume });
  if (built.code !== 0) throw new Error(built.stdout + built.stderr);

  const web = startWeb(volume);
  await waitForWeb(web.url);
  process.env.FAIRMIXES_URL = web.url;

  return () => {
    web.stop();
    removeDir(catalog);
    removeVolume(volume);
  };
}
