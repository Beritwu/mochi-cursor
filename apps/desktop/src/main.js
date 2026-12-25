import { listen, emit } from '@tauri-apps/api/event';
import { isTauri } from '@tauri-apps/api/core';
import { SdfCat } from './sdf-cat.js';

const viewParam = new URLSearchParams(location.search).get('view');
if (viewParam === 'panel') {
  import('./panel.js').then((m) => m.mountPanel()).catch(console.error);
} else if (viewParam === 'toy') {
  import('./toy.js').then((m) => m.mountToy()).catch(console.error);
} else {
  import('./style.css').then(() => bootPet()).catch(console.error);
}

function bootPet() {
  const canvas = document.querySelector('#fallback');
  const ctx = canvas.getContext('2d');
  const native = isTauri();
  const q = new URLSearchParams(location.search);
  const fixed = !native && (q.has('action') || q.has('coat'));
  const actions = [
    'idle', 'walk', 'run', 'sit', 'load', 'lie', 'sleep', 'wake',
    'left', 'right', 'both', 'fall', 'purr', 'stretch', 'meow', 'roll', 'peek', 'feed', 'groom',
    'pounce', 'sniff', 'drool',
  ];
  const ACTIVE_MOTION = new Set([
    'walk', 'run', 'roll', 'fall', 'meow', 'left', 'right', 'both', 'stretch', 'wake', 'purr', 'load', 'feed', 'groom',
    'pounce', 'sniff', 'drool',
  ]);

  const sdfCat = new SdfCat(canvas);

  let state = {
    action: 'idle',
    direction: 6,
    heading: 2.25,
    headYaw: 0,
    eyeLookX: 0,
    eyeLookY: 0,
    cursorDx: 0,
    cursorDy: 0,
    expr: '',
    eyeColor: 'auto',
    glowRim: false,
    laserDot: 'none',
    inlineLaser: false,
    activeToy: 'none',
    toyMenuOpen: false,
    toyToast: '',
    phase: 0,
    gait: 1,
    rollDir: 1,
    loudness: 0.7,
    coat: 'black',
    visible: true,
    opacity: 1,
    fixed,
    hat: 'none',
    glasses: 'none',
    neck: 'none',
    clothes: 'none',
    socks: 'none',
    drag: false,
    park: false,
  };

  if (fixed) {
    const headingParam = q.has('heading') ? Number(q.get('heading')) : undefined;
    const headYawParam = q.has('headYaw') ? Number(q.get('headYaw')) : 0;
    state = {
      ...state,
      action: actions.includes(q.get('action')) ? q.get('action') : 'idle',
      direction: Math.max(0, Math.min(7, Number(q.get('dir')) || 6)),
      heading: Number.isFinite(headingParam) ? headingParam : undefined,
      headYaw: Number.isFinite(headYawParam) ? headYawParam : 0,
      eyeLookX: Number.isFinite(Number(q.get('eyeLookX'))) ? Number(q.get('eyeLookX')) : 0,
      eyeLookY: Number.isFinite(Number(q.get('eyeLookY'))) ? Number(q.get('eyeLookY')) : 0,
      cursorDx: q.has('cursorDx') && Number.isFinite(Number(q.get('cursorDx'))) ? Number(q.get('cursorDx')) : 0.44,
      cursorDy: q.has('cursorDy') && Number.isFinite(Number(q.get('cursorDy'))) ? Number(q.get('cursorDy')) : 0.14,
      expr: q.get('expr') || '',
      eyeColor: q.get('eyeColor') || 'auto',
      glowRim: q.get('glowRim') === '1' || q.get('glowRim') === 'true',
      laserDot: ['red', 'green', 'amber'].includes(q.get('laserDot')) ? q.get('laserDot') : 'none',
      inlineLaser: ['red', 'green', 'amber'].includes(q.get('laserDot')),
      activeToy: ['none', 'laser', 'fish'].includes(q.get('activeToy')) ? q.get('activeToy') : 'none',
      toyMenuOpen: q.get('toyMenuOpen') === '1' || q.get('toyMenuOpen') === 'true',
      toyToast: q.get('toyToast') || '',
      phase: Math.max(0, Math.min(0.9999, Number(q.get('phase')) || 0)),
      rollDir: Number(q.get('rollDir')) < 0 ? -1 : 1,
      clothSway: q.has('clothSway') && Number.isFinite(Number(q.get('clothSway')))
        ? Number(q.get('clothSway'))
        : undefined,
      hat: ['a', 'b'].includes(q.get('hat')) ? q.get('hat') : 'none',
      glasses: ['a', 'b'].includes(q.get('glasses')) ? q.get('glasses') : 'none',
      neck: ['a', 'b'].includes(q.get('neck')) ? q.get('neck') : 'none',
      clothes: ['a', 'b'].includes(q.get('clothes')) ? q.get('clothes') : 'none',
      socks: ['a', 'b'].includes(q.get('socks')) ? q.get('socks') : 'none',
      coat: ['black', 'orange', 'tuxedo', 'white', 'calico'].includes(q.get('coat'))
        ? q.get('coat')
        : 'black',
    };
  }

  let receipt = false;
  let dirty = true;
  let oldKey = '';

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
      state.headYaw,
      state.eyeLookX,
      state.eyeLookY,
      state.laserDot !== 'none' ? state.cursorDx.toFixed(2) : 0,
      state.laserDot !== 'none' ? state.cursorDy.toFixed(2) : 0,
      state.expr,
      state.eyeColor,
      state.glowRim,
      state.laserDot,
      state.activeToy,
      state.toyMenuOpen,
      state.toyToast,
      state.phase,
      state.gait,
      state.rollDir,
      state.coat,
      state.hat,
      state.glasses,
      state.neck,
      state.clothes,
      state.socks,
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

    const result = sdfCat.draw(state);
    if (result) {
      for (const [k, v] of Object.entries(result)) {
        canvas.dataset[k] = String(v);
      }
      canvas.dataset.rendered = 'true';
      sendReadyReceipt('sdf', { view: result.view, slots: result.slots });
    } else {
      canvas.dataset.rendered = 'false';
    }
  }

  let prev = performance.now();
  let start = prev;
  function loop(now) {
    requestAnimationFrame(loop);
    if (native) {
      if (!dirty && sdfCat.isSettling()) dirty = true;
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
}
