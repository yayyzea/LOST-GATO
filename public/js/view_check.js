import { createGameView } from './game_view.js';

/** Runs the loop with a fake browser and handle. Returns a list of failures. */
export async function checkView() {
  let queued = null;
  const doc = Object.assign(new EventTarget(), { hidden: false });
  const env = Object.assign(new EventTarget(), {
    document: doc,
    requestAnimationFrame: (cb) => { queued = cb; return 1; },
    cancelAnimationFrame: () => { queued = null; },
  });
  const updates = [];
  let status = 'Menu';
  const handle = {
    command(name) {
      status = { start: 'Playing', restart: 'Playing', resume: 'Playing', pause: 'Paused', menu: 'Menu' }[name];
      return '[]';
    },
    update(json, dt) { updates.push({ ...JSON.parse(json), dt }); return '[]'; },
    snapshot: () => JSON.stringify({ status, camera_x: 0, player: { x: 0, y: 0 } }),
    load_json() {},
  };
  const canvas = { width: 960, getContext: () => ({ clearRect() {}, fillRect() {} }) };
  const press = (type, code) => env.dispatchEvent(Object.assign(new Event(type, { cancelable: true }), { code }));
  const step = (time) => { const cb = queued; queued = null; cb(time); };
  const failures = [];
  const expect = (ok, what) => { if (!ok) failures.push(what); };

  const view = createGameView({ canvas, handle, env });
  await view.begin();
  step(0);
  press('keydown', 'Space');
  step(16);
  step(32);
  step(5000);
  expect(updates.length === 4, 'one update per frame');
  expect(updates.filter((u) => u.jump).length === 1, 'jump sent once per press');
  expect(updates[3].dt === 0.1, 'dt capped at 0.1');
  press('keydown', 'KeyP');
  step(5016);
  expect(status === 'Paused', 'P pauses');
  status = 'Playing';
  doc.hidden = true;
  doc.dispatchEvent(new Event('visibilitychange'));
  expect(status === 'Paused', 'hidden tab pauses');
  view.dispose();
  expect(queued === null, 'dispose stops the loop');
  return failures;
}