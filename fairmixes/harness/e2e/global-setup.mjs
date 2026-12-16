import { makeCatalog, removeDir, tone } from '../lib/fixtures.mjs';
import { buildSite, createOutVolume, removeVolume, startWeb, waitForWeb } from '../lib/site.mjs';

// One real site for the whole run: two 60 s mixes built by the real builder image and served by
// the real web image. 60 s is long enough to seek around in; the 15-minute fixture arrives
// with the resume feature, which is what needs it.
export default async function globalSetup() {
  const catalog = makeCatalog();
  const volume = createOutVolume();
  tone(catalog, 'Alpha Mix.mp3', { seconds: 60, title: 'Alpha' });
  tone(catalog, 'Beta Mix.mp3', { seconds: 60, title: 'Beta' });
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
