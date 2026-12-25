import './style.css';
import { listen, emit } from '@tauri-apps/api/event';
import { isTauri } from '@tauri-apps/api/core';
import { LayeredPet } from './layered-rig.js';
import { SdfCat } from './sdf-cat.js';

const canvas = document.querySelector('#fallback');
const ctx = canvas.getContext('2d');
const native = isTauri();
const q = new URLSearchParams(location.search);
const fixed = !native && (q.has('action') || q.has('mode') || q.has('coat'));
const actions = [
  'idle', 'walk', 'run', 'sit', 'load', 'lie', 'sleep', 'wake',
  'left', 'right', 'both', 'fall', 'purr', 'stretch', 'meow', 'roll',
];
const ACTIVE_MOTION = new Set([
  'walk', 'run', 'roll', 'fall', 'meow', 'left', 'right', 'both', 'stretch', 'wake', 'purr', 'load',
]);
const ANIMATED_SPRITE = new Set([
  'walk', 'run', 'roll', 'fall', 'purr', 'sleep', 'load', 'meow', 'stretch', 'wake', 'left', 'right', 'both',
]);

const base = import.meta.env.BASE_URL;
const sdfCat = new SdfCat(canvas);
const packs = new Map();
const imagePromises = new Map();
const loadedImages = new Map();

let state = {
  action: 'idle',
  direction: 6,
  heading: 2.25,
  phase: 0,
  gait: 1,
  rollDir: 1,
  loudness: 0.7,
  frame: 'blink-0',
  mirror: false,
  mode: 'sdf',
  coat: 'black',
  visible: true,
  opacity: 1,
  fixed,
  hat: 'none',
  neck: 'none',
  drag: false,
  park: false,
};

if (fixed) {
  const modeParam = q.get('mode');
  const headingParam = q.has('heading') ? Number(q.get('heading')) : undefined;
  state = {
    ...state,
    action: actions.includes(q.get('action')) ? q.get('action') : 'idle',
    direction: Math.max(0, Math.min(7, Number(q.get('dir')) || 6)),
    heading: Number.isFinite(headingParam) ? headingParam : undefined,
    phase: Math.max(0, Math.min(0.9999, Number(q.get('phase')) || 0)),
    rollDir: Number(q.get('rollDir')) < 0 ? -1 : 1,
    hat: ['a', 'b'].includes(q.get('hat')) ? q.get('hat') : 'none',
    neck: ['a', 'b'].includes(q.get('neck')) ? q.get('neck') : 'none',
    mode: ['sdf', 'rig2d', '2d'].includes(modeParam) ? modeParam : 'sdf',
    coat: ['black', 'orange', 'tuxedo', 'white', 'calico'].includes(q.get('coat'))
      ? q.get('coat')
      : 'black',
  };
  if (['sleep', 'lie', 'fall', 'roll'].includes(state.action)) state.frame = state.action;
}

let rig = null;
let receipt = false;
let dirty = true;
let lastSprite = '';
let spriteTicket = 0;
let oldKey = '';
let source = 'loading';

function drawRoundedRect(c, x, y, w, h, r) {
  const rad = Math.min(r, w / 2, h / 2);
  c.beginPath();
  c.moveTo(x + rad, y);
  c.arcTo(x + w, y, x + w, y + h, rad);
  c.arcTo(x + w, y + h, x, y + h, rad);
  c.arcTo(x, y + h, x, y, rad);
  c.arcTo(x, y, x + w, y, rad);
  c.closePath();
}

function drawStatusOverlay(c, cvs, s) {
  const W = cvs.width;
  const sc = W / 384;
  const phase = Number.isFinite(s.phase) ? Math.max(0, Math.min(0.9999, s.phase)) : 0;

  c.save();
  c.setTransform(1, 0, 0, 1, 0, 0);

  if (s.action === 'meow') {
    const bounce = Math.sin(Math.min(1, phase * 1.4) * Math.PI);
    const scale = (0.90 + 0.12 * bounce) * sc;
    const cx = W * 0.69;
    const cy = W * 0.12 - bounce * 5 * sc;
    const pw = 152;
    const ph = 54;

    c.translate(cx, cy);
    c.scale(scale, scale);

    c.fillStyle = '#fffdf6';
    c.strokeStyle = '#2b2425';
    c.lineWidth = 6.5;
    c.lineJoin = 'round';
    c.beginPath();
    c.moveTo(-36, ph / 2 - 4);
    c.lineTo(-56, ph / 2 + 18);
    c.lineTo(-14, ph / 2 - 4);
    c.closePath();
    c.fill();
    c.stroke();

    drawRoundedRect(c, -pw / 2, -ph / 2, pw, ph, 22);
    c.fill();
    c.stroke();

    c.fillStyle = '#fffdf6';
    c.fillRect(-34, ph / 2 - 11, 22, 11);

    c.fillStyle = '#2b2425';
    c.font = '900 30px "Segoe UI", "Arial Rounded MT Bold", system-ui, sans-serif';
    c.textAlign = 'center';
    c.textBaseline = 'middle';
    c.fillText('MEOW!', 0, 2);
  } else if (s.action === 'sleep') {
    c.textAlign = 'center';
    c.textBaseline = 'middle';
    const items = [
      { ch: 'z', offset: 0, baseX: W * 0.66, baseY: W * 0.30, size: 32 },
      { ch: 'Z', offset: 0.5, baseX: W * 0.79, baseY: W * 0.21, size: 44 },
    ];
    for (const it of items) {
      const p = (phase + it.offset) % 1;
      const alpha = Math.sin(p * Math.PI);
      const y = it.baseY - p * 34 * sc;
      c.globalAlpha = Math.max(0.12, alpha * 0.95);
      c.font = `900 ${Math.round(it.size * sc)}px "Segoe UI", system-ui, sans-serif`;
      c.lineWidth = 7 * sc;
      c.strokeStyle = '#fffdf6';
      c.strokeText(it.ch, it.baseX, y);
      c.fillStyle = '#55656b';
      c.fillText(it.ch, it.baseX, y);
    }
  } else if (s.action === 'left' || s.action === 'right' || s.action === 'both') {
    if (phase >= 0.08 && phase <= 0.72) {
      const t = (phase - 0.08) / 0.64;
      const pop = Math.sin(t * Math.PI);
      const drawBurst = (bx, by, dirSign) => {
        c.save();
        c.translate(bx, by);
        c.scale(sc, sc);
        c.globalAlpha = Math.max(0.25, pop);
        for (const a of [-0.65, -0.1, 0.45]) {
          const ang = dirSign < 0 ? Math.PI - a : a;
          const r0 = 10 + t * 14;
          const r1 = r0 + 26 + pop * 12;
          c.lineCap = 'round';
          c.strokeStyle = '#fffdf6';
          c.lineWidth = 13;
          c.beginPath();
          c.moveTo(Math.cos(ang) * r0, Math.sin(ang) * r0);
          c.lineTo(Math.cos(ang) * r1, Math.sin(ang) * r1);
          c.stroke();

          c.strokeStyle = '#2b2425';
          c.lineWidth = 6.5;
          c.beginPath();
          c.moveTo(Math.cos(ang) * r0, Math.sin(ang) * r0);
          c.lineTo(Math.cos(ang) * r1, Math.sin(ang) * r1);
          c.stroke();
        }
        c.restore();
      };
      if (s.action === 'left' || s.action === 'both') drawBurst(W * 0.14, W * 0.65, -1);
      if (s.action === 'right' || s.action === 'both') drawBurst(W * 0.86, W * 0.65, 1);
    }
  } else if (s.action === 'roll') {
    const bounce = Math.sin(phase * 4 * Math.PI) * 7 * sc;
    const drawChevron = (cx, cy, dir) => {
      c.save();
      c.translate(cx, cy);
      c.scale(sc, sc);
      c.lineCap = 'round';
      c.lineJoin = 'round';
      c.beginPath();
      c.moveTo(-14, dir * 7);
      c.lineTo(0, -dir * 7);
      c.lineTo(14, dir * 7);
      c.strokeStyle = '#fffdf6';
      c.lineWidth = 12;
      c.stroke();
      c.strokeStyle = '#2b2425';
      c.lineWidth = 6;
      c.stroke();
      c.restore();
    };
    drawChevron(W * 0.82, W * 0.15 + bounce * 0.5, 1);
    drawChevron(W * 0.82, W * 0.25 + bounce * 0.5, -1);
  } else if (s.action === 'fall') {
    const stars = [
      { cx: W * 0.34, cy: W * 0.15, offset: 0, sz: 34 },
      { cx: W * 0.66, cy: W * 0.14, offset: 0.5, sz: 28 },
    ];
    for (const st of stars) {
      const a = (phase * 2 + st.offset) * Math.PI * 2;
      const sx = st.cx + Math.cos(a) * 16 * sc;
      const sy = st.cy + Math.sin(a) * 8 * sc;
      c.font = `900 ${Math.round(st.sz * sc)}px "Segoe UI", system-ui, sans-serif`;
      c.textAlign = 'center';
      c.textBaseline = 'middle';
      c.lineWidth = 7 * sc;
      c.strokeStyle = '#fffdf6';
      c.strokeText('✦', sx, sy);
      c.fillStyle = '#f5b82e';
      c.fillText('✦', sx, sy);
    }
  } else if (s.action === 'purr') {
    const waves = [
      { x: W * 0.17, y: W * 0.24, offset: 0 },
      { x: W * 0.84, y: W * 0.16, offset: 0.45 },
    ];
    for (const wv of waves) {
      const p = (phase + wv.offset) % 1;
      const alpha = Math.sin(p * Math.PI);
      const y = wv.y - p * 18 * sc;
      c.globalAlpha = Math.max(0.25, alpha * 0.98);
      c.font = `900 ${Math.round(34 * sc)}px "Segoe UI", system-ui, sans-serif`;
      c.textAlign = 'center';
      c.textBaseline = 'middle';
      c.lineWidth = 7 * sc;
      c.strokeStyle = '#fffdf6';
      c.strokeText('~', wv.x, y);
      c.fillStyle = '#e07a9a';
      c.fillText('~', wv.x, y);
    }
  } else if (s.action === 'load') {
    const pw = 110 * sc;
    const ph = 44 * sc;
    const cx = W * 0.72;
    const cy = W * 0.11;
    drawRoundedRect(c, cx - pw / 2, cy - ph / 2, pw, ph, 22 * sc);
    c.fillStyle = '#fffdf6';
    c.fill();
    c.lineWidth = 6 * sc;
    c.strokeStyle = '#2b2425';
    c.stroke();

    for (let i = 0; i < 3; i++) {
      const wave = Math.sin((phase * 2 + i * 0.33) * Math.PI * 2);
      const dy = Math.min(0, wave) * 6 * sc;
      c.beginPath();
      c.arc(cx + (-26 + i * 26) * sc, cy + dy + 2 * sc, 7.5 * sc, 0, Math.PI * 2);
      c.fillStyle = '#2b2425';
      c.fill();
    }
  }

  c.restore();
}

async function pack(id) {
  if (!['black', 'orange'].includes(id)) id = 'black';
  if (!packs.has(id)) {
    packs.set(
      id,
      fetch(base + 'packs/' + id + '/manifest.json').then((r) => {
        if (!r.ok) throw Error('sprite pack unavailable');
        return r.json();
      }),
    );
  }
  return packs.get(id);
}

function renderSpriteFrame(im, s) {
  const W = canvas.width;
  const H = canvas.height;
  const phase = Number.isFinite(s.phase) ? Math.max(0, Math.min(0.9999, s.phase)) : 0;
  const bob =
    s.action === 'walk' || s.action === 'run'
      ? -Math.abs(Math.sin(phase * 2 * Math.PI)) * 12
      : 0;
  const dw = W * 0.90;
  const dh = H * 0.90;

  ctx.setTransform(1, 0, 0, 1, 0, 0);
  ctx.clearRect(0, 0, W, H);
  ctx.save();
  ctx.imageSmoothingEnabled = true;
  ctx.imageSmoothingQuality = 'high';
  ctx.translate(W / 2, H / 2 + H * 0.035 + bob);
  if (s.mirror) ctx.scale(-1, 1);
  if (s.action === 'purr') ctx.rotate(Math.sin(phase * 2 * Math.PI) * 0.08);
  if (s.action === 'roll') {
    ctx.translate(0, -Math.abs(Math.sin(phase * 4 * Math.PI)) * 16);
    ctx.rotate(Math.sin(phase * 4 * Math.PI) * 0.14);
  }
  if (s.action === 'fall') ctx.rotate(Math.sin(phase * 4 * Math.PI) * 0.12);
  if (s.action === 'sleep') {
    ctx.scale(1, 1 + Math.sin(phase * 2 * Math.PI) * 0.02);
  }
  ctx.drawImage(im, -dw / 2, -dh / 2, dw, dh);
  ctx.restore();
  drawStatusOverlay(ctx, canvas, s);
}

async function drawSprite(s) {
  const phaseBucket = ANIMATED_SPRITE.has(s.action) ? Math.round((s.phase || 0) * 60) : 0;
  const token = `${s.coat}/${s.frame}/${s.mirror}/${s.action}/${phaseBucket}`;
  if (token === lastSprite) return;
  lastSprite = token;
  const ticket = ++spriteTicket;
  try {
    const p = await pack(s.coat);
    const relPath = p.frames[s.frame] || p.frames.idle || p.frames['blink-0'];
    if (!relPath || !/^([a-z0-9_-]+\/)*[a-z0-9_-]+\.png$/i.test(relPath)) {
      throw Error('invalid frame');
    }
    const url = base + 'packs/' + p.id + '/' + relPath;
    if (loadedImages.has(url)) {
      if (ticket !== spriteTicket) return;
      renderSpriteFrame(loadedImages.get(url), s);
      return;
    }
    if (!imagePromises.has(url)) {
      imagePromises.set(
        url,
        new Promise((resolve, reject) => {
          const im = new Image();
          im.onload = () => {
            loadedImages.set(url, im);
            resolve(im);
          };
          im.onerror = reject;
          im.src = url;
        }),
      );
    }
    const im = await imagePromises.get(url);
    if (ticket !== spriteTicket) return;
    renderSpriteFrame(im, s);
  } catch {
    if (ticket === spriteTicket) lastSprite = '';
  }
}

function sendReadyReceipt(rendererName, extra) {
  if (receipt) return;
  let n = 0;
  const a = ctx.getImageData(0, 0, canvas.width, canvas.height).data;
  for (let i = 3; i < a.length; i += 4) if (a[i] > 32) n++;
  if (n > 100) {
    receipt = true;
    canvas.dataset.paintedPixels = String(n);
    if (native) {
      const payload = { renderer: rendererName, paintedPixels: n, ...extra };
      void emit('pet-ready', payload);
      setTimeout(() => void emit('pet-ready', payload), 800);
    }
  }
}

function useFrame(s) {
  state = { ...state, ...s, fixed };
  canvas.hidden = state.visible === false;
  canvas.style.opacity = Number.isFinite(state.opacity) ? String(state.opacity) : '1';
  const key = [
    state.action,
    state.direction,
    state.heading,
    state.phase,
    state.gait,
    state.rollDir,
    state.frame,
    state.mirror,
    state.mode,
    state.coat,
    state.hat,
    state.neck,
    state.visible,
  ].join('|');
  if (oldKey !== key) {
    oldKey = key;
    dirty = true;
  }
}

function paint() {
  if (!dirty || !state.visible) return;
  dirty = false;

  if (state.mode === 'sdf') {
    const result = sdfCat.draw(state);
    if (result) {
      ++spriteTicket;
      lastSprite = '';
      source = 'sdf';
      for (const [k, v] of Object.entries(result)) {
        canvas.dataset[k] = String(v);
      }
      canvas.dataset.rendered = 'true';
      sendReadyReceipt('sdf', { view: result.view, slots: result.slots });
      return;
    }
  }

  let result = null;
  if (rig && state.mode === 'rig2d' && state.coat === 'black') {
    try {
      result = rig.draw(state);
    } catch (e) {
      console.error('Layered asset error', e);
    }
  }
  if (result) {
    ++spriteTicket;
    lastSprite = '';
    source = result.source;
    for (const [k, v] of Object.entries(result)) {
      canvas.dataset[k] = Array.isArray(v) ? JSON.stringify(v) : String(v);
    }
    canvas.dataset.renderer = source;
    canvas.dataset.rendered = 'true';
    drawStatusOverlay(ctx, canvas, state);
    sendReadyReceipt('openbone', { view: result.view, slots: result.slots });
  } else {
    if (source !== 'sprite') {
      lastSprite = '';
      source = 'sprite';
    }
    canvas.dataset.renderer = 'sprite';
    canvas.dataset.requested = state.action;
    canvas.dataset.clip = state.frame;
    canvas.dataset.hat = 'none';
    canvas.dataset.neck = 'none';
    canvas.dataset.rendered = 'false';
    void drawSprite(state);
  }
}

let prev = performance.now();
let start = prev;
function loop(now) {
  requestAnimationFrame(loop);
  if (native) {
    paint();
    return;
  }
  const interval = ACTIVE_MOTION.has(state.action)
    ? 16
    : state.action === 'sleep'
      ? 100
      : 80;
  if (now - prev < interval) return;
  prev = now;
  if (!fixed) {
    state.phase = ((now - start) % 1300) / 1300;
    dirty = true;
  }
  paint();
}

function syncCanvasSize() {
  if (!native) return;
  const css = Math.min(window.innerWidth || 128, window.innerHeight || 128);
  const dpr = window.devicePixelRatio || 1;
  // Exact 2.0x physical backing ratio so Chromium's bilinear downscale performs crisp 4x box SSAA.
  const target = Math.min(512, Math.max(192, Math.round(css * dpr * 2)));
  if (canvas.width !== target || canvas.height !== target) {
    canvas.width = target;
    canvas.height = target;
    oldKey = '';
    dirty = true;
    paint();
  }
}

syncCanvasSize();
if (native) {
  window.addEventListener('resize', syncCanvasSize);
}

useFrame(state);
paint();
requestAnimationFrame(loop);
LayeredPet.load(canvas, base)
  .then((p) => {
    rig = p;
    if (state.mode === 'rig2d') {
      dirty = true;
      paint();
    }
  })
  .catch((e) => {
    console.warn('Layered pack unavailable; original sprite fallback', e);
  });

if (native) {
  listen('pet-frame', (e) => useFrame(e.payload)).catch(console.error);
} else if (!fixed) {
  let i = 0;
  const preview = ['idle', 'walk', 'run', 'left', 'meow', 'roll', 'purr', 'fall', 'load', 'sleep'];
  setInterval(() => {
    i++;
    start = performance.now();
    useFrame({
      action: preview[i % preview.length],
      heading: ((i % 8) / 8) * Math.PI * 2 - Math.PI,
      hat: ['none', 'a', 'b'][i % 3],
      neck: ['none', 'b', 'a'][i % 3],
      phase: 0,
    });
  }, 2200);
}
