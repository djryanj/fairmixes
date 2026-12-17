import http from 'node:http';

// A stand-in for everything between a phone and the pod: it throttles audio like a mobile link,
// and `down()` makes the whole path vanish the way a restarting pod does (in-flight responses are
// cut, new requests get a 502 as an ingress would send) until `up()`.
export async function startFlakyProxy({ upstream, rate = Infinity }) {
  const target = new URL(upstream);
  let isDown = false;
  let bytesPerSecond = rate;
  const open = new Set();
  const requests = [];

  const sleep = ms => new Promise(resolve => setTimeout(resolve, ms));

  const server = http.createServer((clientReq, clientRes) => {
    const audio = /\.(opus|mp3|m4a)$/.test(clientReq.url);
    const log = outcome => audio && requests.push({ range: clientReq.headers.range ?? '-', outcome });

    if (isDown) {
      clientRes.writeHead(502);
      clientRes.end('Bad Gateway');
      log('502');
      return;
    }

    const toUpstream = http.request({
      host: target.hostname, port: target.port, path: clientReq.url, method: clientReq.method,
      headers: { ...clientReq.headers, connection: 'close' }
    }, response => {
      clientRes.writeHead(response.statusCode, response.headers);
      open.add(clientRes);
      response.on('data', async chunk => {
        response.pause();
        for (let i = 0; i < chunk.length && !clientRes.destroyed; i += 8192) {
          const piece = chunk.subarray(i, i + 8192);
          clientRes.write(piece);
          if (audio && bytesPerSecond !== Infinity) await sleep(piece.length / bytesPerSecond * 1000);
        }
        response.resume();
      });
      response.on('end', () => { open.delete(clientRes); clientRes.end(); log('complete'); });
      response.on('error', () => clientRes.destroy());
    });
    toUpstream.on('error', () => {
      if (!clientRes.headersSent) { clientRes.writeHead(502); clientRes.end(); } else clientRes.destroy();
    });
    clientReq.on('close', () => toUpstream.destroy());
    toUpstream.end();
  });

  await new Promise(resolve => server.listen(0, '127.0.0.1', resolve));

  return {
    url: `http://127.0.0.1:${server.address().port}`,
    requests,
    down() {
      isDown = true;
      for (const response of open) response.destroy();
      open.clear();
    },
    up() { isDown = false; },
    close: () => new Promise(resolve => { server.closeAllConnections(); server.close(resolve); })
  };
}
