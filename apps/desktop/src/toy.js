import { isTauri } from '@tauri-apps/api/core';
import { emit, listen } from '@tauri-apps/api/event';
import { drawDetailedFish } from './fish-art.js';

const LASER_COLORS = {
  red:   { core: '#ff3048', mid: 'rgba(255, 48, 72, 0.72)', glow: 'rgba(255, 48, 72, 0.24)' },
  green: { core: '#22e568', mid: 'rgba(34, 229, 104, 0.72)', glow: 'rgba(34, 229, 104, 0.24)' },
  amber: { core: '#ffbb1f', mid: 'rgba(255, 187, 31, 0.72)', glow: 'rgba(255, 187, 31, 0.24)' },
};

export function mountToy() {
  document.title = 'Popurrs Toy';
  document.documentElement.style.background = 'transparent';
  document.body.style.cssText = 'margin:0;padding:0;overflow:hidden;background:transparent;width:100vw;height:100vh;display:flex;align-items:center;justify-content:center;pointer-events:none;';
  const canvas = document.querySelector('#fallback');
  const ctx = canvas.getContext('2d');
  const native = isTauri();
  const q = new URLSearchParams(location.search);

  let state = {
    kind: ['laser', 'fish'].includes(q.get('kind')) ? q.get('kind') : 'none',
    color: ['red', 'green', 'amber'].includes(q.get('color')) ? q.get('color') : 'red',
    eatProgress: q.has('eat') ? Math.max(0, Math.min(1, Number(q.get('eat')) || 0)) : 0,
    visible: q.has('kind') ? q.get('kind') !== 'none' : false,
  };
  let dropAt = performance.now();
  let rafId = 0;

  function syncSize() {
    const css = Math.min(window.innerWidth || 84, window.innerHeight || 84);
    const dpr = Math.min(2, window.devicePixelRatio || 1);
    const px = Math.max(84, Math.round(css * dpr));
    if (canvas.width !== px || canvas.height !== px) {
      canvas.width = px;
      canvas.height = px;
    }
    canvas.style.width = `${css}px`;
    canvas.style.height = `${css}px`;
  }

  function drawLaser(now) {
    const w = canvas.width;
    const h = canvas.height;
    const cx = w * 0.5;
    const cy = h * 0.5;
    const r = Math.min(w, h) * 0.38;
    const lc = LASER_COLORS[state.color] || LASER_COLORS.red;
    const pulse = 1 + 0.14 * Math.sin(now * 0.014);
    const rg = ctx.createRadialGradient(cx, cy, r * 0.06, cx, cy, r * pulse);
    rg.addColorStop(0.0, '#ffffff');
    rg.addColorStop(0.24, lc.core);
    rg.addColorStop(0.58, lc.mid);
    rg.addColorStop(0.86, lc.glow);
    rg.addColorStop(1.0, 'rgba(0,0,0,0)');
    ctx.fillStyle = rg;
    ctx.beginPath();
    ctx.arc(cx, cy, r * pulse, 0, Math.PI * 2);
    ctx.fill();

    // Crisp saturated ring + white pinpoint center so it pops on both light and dark wallpapers
    ctx.strokeStyle = lc.core;
    ctx.lineWidth = Math.max(2, r * 0.09);
    ctx.beginPath();
    ctx.arc(cx, cy, r * 0.34, 0, Math.PI * 2);
    ctx.stroke();

    ctx.fillStyle = '#ffffff';
    ctx.beginPath();
    ctx.arc(cx, cy, r * 0.18, 0, Math.PI * 2);
    ctx.fill();
  }

  function drawFish(now) {
    const w = canvas.width;
    const h = canvas.height;
    const sc = Math.min(w, h) / 84;
    const bite = Math.max(0, Math.min(1, state.eatProgress));
    const age = native ? Math.min(1, (now - dropAt) / 260) : 1;
    const dropOff = (1 - Math.sin(age * Math.PI * 0.5)) * 18 * sc;
    const squash = age < 1 ? 1 + (1 - age) * 0.12 : 1;
    drawDetailedFish(ctx, {
      x: w * 0.5,
      y: h * 0.54,
      scale: sc * 1.12,
      bite,
      timeSec: now * 0.001,
      dropOffset: dropOff,
      squash,
      showAroma: true,
      showCrumbs: true,
    });
  }

  function frame(now) {
    rafId = 0;
    if (window.innerWidth > 0 && window.innerHeight > 0) syncSize();
    ctx.clearRect(0, 0, canvas.width, canvas.height);
    if (!state.visible || state.kind === 'none') {
      return;
    }
    if (state.kind === 'laser') drawLaser(now);
    else if (state.kind === 'fish') drawFish(now);
    if (native) {
      rafId = requestAnimationFrame(frame);
    }
  }

  function kick() {
    if (!rafId && state.visible && state.kind !== 'none') {
      rafId = requestAnimationFrame(frame);
    }
  }

  syncSize();
  window.addEventListener('resize', syncSize);
  frame(performance.now());
  kick();

  if (native) {
    listen('toy-frame', (ev) => {
      const p = ev.payload || {};
      const nextKind = ['laser', 'fish'].includes(p.kind) ? p.kind : 'none';
      const becameFish = nextKind === 'fish' && state.kind !== 'fish';
      state = {
        kind: nextKind,
        color: ['red', 'green', 'amber'].includes(p.color) ? p.color : 'red',
        eatProgress: Number.isFinite(p.eatProgress) ? Math.max(0, Math.min(1, p.eatProgress)) : 0,
        visible: Boolean(p.visible) && nextKind !== 'none',
      };
      if (becameFish) dropAt = performance.now();
      if (state.visible) {
        kick();
      } else {
        if (rafId) cancelAnimationFrame(rafId);
        rafId = 0;
        ctx.clearRect(0, 0, canvas.width, canvas.height);
      }
    }).catch(console.error);
    void emit('toy-ready', { ok: true }).catch(() => {});
  }
}
