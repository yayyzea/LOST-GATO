import { createInput } from './input.js';

const MAX_DT = 0.1;

export function createGameView({ canvas, handle, settings = {}, onEvent = () => {}, onExit = () => {}, env = window }) {
  const ctx = canvas.getContext('2d');
  let input = null;
  let frameId = null;
  let last = null;

  const snapshot = () => JSON.parse(handle.snapshot());

  // Events arrive as "Name" or { "Name": data }.
  function emit(json) {
    for (const event of JSON.parse(json)) {
      if (typeof event === 'string') onEvent(event, {});
      else for (const [name, data] of Object.entries(event)) onEvent(name, data);
    }
  }
  const command = (name) => emit(handle.command(name));

  // Temporary drawing; the real renderer replaces this in task 2.4.
  function draw(s) {
    ctx.clearRect(0, 0, canvas.width, canvas.height);
    const scale = canvas.width / 1920;
    ctx.fillRect((s.player.x - s.camera_x) * scale - 8, s.player.y * scale - 8, 16, 16);
  }

  function frame(now) {
    const dt = last === null ? 0 : Math.max(0, Math.min((now - last) / 1000, MAX_DT));
    last = now;
    if (input.takePause()) {
      const { status } = snapshot();
      if (status === 'Playing') command('pause');
      else if (status === 'Paused') command('resume');
    }
    emit(handle.update(JSON.stringify(input.read()), dt));
    draw(snapshot());
    frameId = env.requestAnimationFrame(frame);
  }

  function onVisibility() {
    if (!env.document.hidden) return;
    input.reset();
    if (snapshot().status === 'Playing') command('pause');
  }

  function dispose() {
    if (frameId !== null) env.cancelAnimationFrame(frameId);
    frameId = null;
    last = null;
    input?.dispose();
    input = null;
    env.document.removeEventListener('visibilitychange', onVisibility);
  }

  async function begin({ resume = false, save } = {}) {
    dispose();
    command('menu');
    if (resume && save) {
      handle.load_json(typeof save === 'string' ? save : JSON.stringify(save));
      command('start');
    } else {
      command('restart'); // "start" alone would keep the previous game's state
    }
    input = createInput(env);
    env.document.addEventListener('visibilitychange', onVisibility);
    frameId = env.requestAnimationFrame(frame);
  }

  return { begin, dispose };
}