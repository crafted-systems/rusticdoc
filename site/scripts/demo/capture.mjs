// Draws demo.html frame by frame with a headless Chrome and writes the frames
// as PNG files: node capture.mjs <out-dir> [frames-per-second]
// Needs Chrome (CHROME names the binary) and Node.js 22 or newer, and nothing
// from npm. demo.sh turns the frames into the GIF and the video.
import { spawn } from 'node:child_process';
import { mkdir, mkdtemp, rm, writeFile } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import path from 'node:path';
import { pathToFileURL } from 'node:url';

const out = process.argv[2] ?? 'frames';
const fps = Number(process.argv[3] ?? 15);
const chrome = process.env.CHROME ?? '/Applications/Google Chrome.app/Contents/MacOS/Google Chrome';
const port = 9333 + Math.floor(Math.random() * 500);
const profile = await mkdtemp(path.join(tmpdir(), 'rusticdoc-demo-'));
const page = pathToFileURL(path.join(import.meta.dirname, 'demo.html')).href + '?still=0';

const browser = spawn(chrome, ['--headless=new', `--remote-debugging-port=${port}`, `--user-data-dir=${profile}`,
  '--hide-scrollbars', '--force-device-scale-factor=1.5', '--window-size=1280,720', page], { stdio: 'ignore' });
try {
  let target;
  for (let i = 0; i < 100 && !target; i++) {
    await new Promise((r) => setTimeout(r, 100));
    target = await fetch(`http://127.0.0.1:${port}/json`).then((r) => r.json()).then((l) => l.find((t) => t.type === 'page'), () => undefined);
  }
  if (!target) throw new Error('Chrome did not start');
  const socket = new WebSocket(target.webSocketDebuggerUrl);
  await new Promise((resolve, reject) => { socket.onopen = resolve; socket.onerror = reject; });
  let next = 0;
  const waiting = new Map();
  socket.onmessage = (event) => {
    const message = JSON.parse(event.data);
    if (message.id && waiting.has(message.id)) { waiting.get(message.id)(message); waiting.delete(message.id); }
  };
  const send = (method, params = {}) => new Promise((resolve, reject) => {
    const id = ++next;
    waiting.set(id, (m) => (m.error ? reject(new Error(`${method}: ${m.error.message}`)) : resolve(m.result)));
    socket.send(JSON.stringify({ id, method, params }));
  });
  const evaluate = (expression) => send('Runtime.evaluate', { expression, awaitPromise: true, returnByValue: true }).then((r) => r.result.value);

  await send('Emulation.setDeviceMetricsOverride', { width: 1280, height: 720, deviceScaleFactor: 1.5, mobile: false });
  // Both pages must be decoded before the first frame.
  await evaluate(`Promise.all(['template.png', 'invoice.png'].map((src) => { const i = new Image(); i.src = src; return i.decode(); })).then(() => window.LENGTH)`);
  const length = await evaluate('window.LENGTH');
  await mkdir(out, { recursive: true });
  const frames = Math.round(length * fps);
  for (let i = 0; i < frames; i++) {
    await evaluate(`window.seek(${i / fps}); new Promise((r) => requestAnimationFrame(() => requestAnimationFrame(r)))`);
    const shot = await send('Page.captureScreenshot', { format: 'png' });
    await writeFile(path.join(out, `${String(i).padStart(4, '0')}.png`), Buffer.from(shot.data, 'base64'));
  }
  socket.close();
  console.log(`${frames} frames at ${fps} a second in ${out}`);
} finally {
  browser.kill();
  await rm(profile, { recursive: true, force: true }).catch(() => {});
}
