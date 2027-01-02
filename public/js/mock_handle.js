// Stand-in for the WASM GameHandle. The rules are simplified on purpose.
const WIND = [[95, 72, 3], [90, 60, 3], [85, 48, 2], [80, 40, 2], [75, 32, 2], [70, 24, 1], [60, 12, 1]];

export class MockHandle {
  constructor() {
    this.attempts = 0;
    this.status = 'Menu';
    this.reset();
  }

  reset() {
    Object.assign(this, { x: 15240, y: 540, elapsed: 0, checkpoint: 0, hiding: false, moving: false });
  }

  command(name) {
    const events = [];
    const s = this.status;
    if (name === 'start' && s === 'Menu') { this.status = 'Playing'; events.push('Started'); }
    else if (name === 'restart' || (name === 'start' && (s === 'Won' || s === 'Lost'))) {
      this.attempts += 1; this.reset(); this.status = 'Playing'; events.push('Restarted');
    } else if (name === 'pause' && s === 'Playing') { this.status = 'Paused'; events.push('Paused'); }
    else if (name === 'resume' && s === 'Paused') { this.status = 'Playing'; events.push('Resumed'); }
    else if (name === 'menu') this.status = 'Menu';
    else if (!['start', 'pause', 'resume'].includes(name)) throw new Error('perintah tidak dikenal');
    return JSON.stringify(events);
  }

  wind() {
    const percent = Math.min(100, (this.elapsed / 150) * 100);
    const level = WIND.find(([threshold]) => percent >= threshold);
    return { percent, push: level ? level[1] : 0, stage: level ? level[2] : 0 };
  }

  update(inputJson, dt) {
    const input = JSON.parse(inputJson);
    const events = [];
    if (this.status !== 'Playing') return '[]';

    this.elapsed += dt;
    if (this.elapsed >= 150) { this.status = 'Lost'; return JSON.stringify(['RainExpired']); }

    if (input.interact) {
      this.hiding = !this.hiding;
      events.push(this.hiding ? 'EnteredBox' : 'LeftBox');
    }
    if (input.jump && !this.hiding) events.push('Jumped');

    this.moving = !this.hiding && (input.dx !== 0 || input.dy !== 0);
    if (!this.hiding) {
      const speed = input.run ? 160 : 96;
      const length = Math.hypot(input.dx, input.dy) || 1;
      this.x += ((input.dx / length) * speed + this.wind().push) * dt;
      this.y += (input.dy / length) * speed * dt;
      this.x = Math.max(16, Math.min(15344, this.x));
      this.y = Math.max(16, Math.min(1064, this.y));
    }

    const next = [11520, 5760][this.checkpoint];
    if (next !== undefined && this.x <= next) {
      this.checkpoint += 1;
      events.push({ CheckpointReached: { index: this.checkpoint, elapsed_seconds: this.elapsed } });
    }
    if (this.x <= 320) { this.status = 'Won'; events.push('Won'); }
    return JSON.stringify(events);
  }

  snapshot() {
    const { percent, push, stage } = this.wind();
    return JSON.stringify({
      status: this.status,
      rain_percent: percent,
      remaining_seconds: 150 - this.elapsed,
      weather: 'Clear', // placeholder value
      wind_stage: stage,
      wind_push: push,
      checkpoint: this.checkpoint,
      attempts: this.attempts,
      camera_x: Math.max(0, Math.min(13440, this.x - 960)),
      player: {
        x: this.x, y: this.y, facing: [-1, 0],
        animation: this.moving ? 'walk' : 'idle', // placeholder values
        wet: false, hiding: this.hiding,
      },
      enemies: [{ kind: 'Dog', x: 14500, y: 400, facing: [0, 1], mode: 'Patrol', range: 144, cone_degrees: 90 }],
      vehicles: [{ kind: 'Bajaj', rect: [14000, 200, 64, 64] }],
      stream: null,
    });
  }

  save_json() {
    return JSON.stringify({ checkpoint: this.checkpoint, elapsed_seconds: this.elapsed, attempts: this.attempts });
  }

  load_json(json) {
    const save = JSON.parse(json);
    this.reset();
    this.checkpoint = save.checkpoint;
    this.elapsed = save.elapsed_seconds;
    this.attempts = save.attempts;
    this.x = [15240, 11520, 5760][save.checkpoint];
  }

  analysis_json() {
    return JSON.stringify([{ topic: 'T04 (mock)', detail: 'contoh' }]);
  }

  map_json() {
    return JSON.stringify({ width: 15360, height: 1080 }); // real format still unknown
  }

  // Mock only: force a status to test overlays.
  debugSet(status) { this.status = status; }
}