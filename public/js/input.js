const USED = new Set([
  'KeyW', 'KeyA', 'KeyS', 'KeyD', 'ArrowUp', 'ArrowDown', 'ArrowLeft', 'ArrowRight',
  'ShiftLeft', 'ShiftRight', 'Space', 'KeyE', 'Escape', 'KeyP',
]);

export function createInput(target = window) {
  const held = new Set();
  let jump = false, interact = false, pause = false;

  const any = (...codes) => codes.some((c) => held.has(c));
  const reset = () => { held.clear(); jump = interact = pause = false; };

  const onDown = (e) => {
    if (!USED.has(e.code)) return;
    // Let form controls and focused buttons keep their own keys.
    if (e.target?.closest?.('input, select, textarea')) return;
    if (e.code === 'Space' && e.target?.closest?.('button')) return;
    e.preventDefault();
    if (!e.repeat && !held.has(e.code)) {
      if (e.code === 'Space') jump = true;
      if (e.code === 'KeyE') interact = true;
      if (e.code === 'Escape' || e.code === 'KeyP') pause = true;
    }
    held.add(e.code);
  };
  const onUp = (e) => held.delete(e.code);

  target.addEventListener('keydown', onDown);
  target.addEventListener('keyup', onUp);
  target.addEventListener('blur', reset);

  return {
    /** Call once per frame. Jump and interact are reported once per press. */
    read() {
      const input = {
        dx: any('KeyD', 'ArrowRight') - any('KeyA', 'ArrowLeft'),
        dy: any('KeyS', 'ArrowDown') - any('KeyW', 'ArrowUp'),
        run: any('ShiftLeft', 'ShiftRight'),
        jump,
        interact,
      };
      jump = interact = false;
      return input;
    },
    takePause() {
      const p = pause;
      pause = false;
      return p;
    },
    reset,
    dispose() {
      target.removeEventListener('keydown', onDown);
      target.removeEventListener('keyup', onUp);
      target.removeEventListener('blur', reset);
      reset();
    },
  };
}