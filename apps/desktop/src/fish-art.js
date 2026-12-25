// Hand-crafted cartoon dried fish (niboshi) illustration with progressive bite & exposed fishbone stages.
export function drawDetailedFish(ctx, opts = {}) {
  const {
    x = 0,
    y = 0,
    scale = 1,
    bite = 0,
    timeSec = 0,
    dropOffset = 0,
    squash = 1,
    showAroma = true,
    showCrumbs = true,
  } = opts;

  const b = Math.max(0, Math.min(1, Number.isFinite(bite) ? bite : 0));
  if (b >= 0.995) return;

  ctx.save();
  ctx.translate(x, y - dropOffset);
  ctx.scale(scale * squash, scale / squash);
  ctx.globalAlpha = b > 0.85 ? 1 - (b - 0.85) / 0.15 : 1;

  // Soft ground contact shadow shrinking as fish is eaten
  ctx.fillStyle = 'rgba(0, 0, 0, 0.20)';
  ctx.beginPath();
  ctx.ellipse(-b * 6, 12.5, Math.max(5, 25 * (1 - b * 0.58)), 5.2, 0, 0, Math.PI * 2);
  ctx.fill();

  // Gentle curling golden aroma wisps while intact
  if (showAroma && b < 0.12) {
    ctx.lineCap = 'round';
    for (let i = -1; i <= 1; i++) {
      const wave = (timeSec * 1.15 + (i + 1) * 0.33) % 1;
      const bx = i * 11.5;
      const by = -14 - wave * 12;
      ctx.globalAlpha = (1 - wave) * 0.88;
      ctx.strokeStyle = 'rgba(255, 240, 196, 0.95)';
      ctx.lineWidth = 2.6;
      ctx.beginPath();
      ctx.moveTo(bx, by + 5);
      ctx.quadraticCurveTo(bx - 4.2, by + 1, bx + 1.4, by - 4.5);
      ctx.stroke();
      ctx.strokeStyle = 'rgba(218, 152, 54, 0.55)';
      ctx.lineWidth = 1.2;
      ctx.stroke();
    }
    ctx.globalAlpha = 1;
  }

  // Subtle nibble shake during chewing
  if (b > 0.08 && b < 0.95) {
    ctx.translate(Math.sin(timeSec * 28) * 1.3, 0);
  }

  // Helper: trace full tapered niboshi body silhouette
  const traceBody = () => {
    ctx.beginPath();
    ctx.moveTo(22.5, -0.5);
    ctx.bezierCurveTo(19, -9.8, 4, -11.8, -14.5, -5.2);
    ctx.lineTo(-17.5, -3.4);
    ctx.lineTo(-17.5, 3.6);
    ctx.lineTo(-14.5, 5.2);
    ctx.bezierCurveTo(4, 10.6, 19, 8.8, 22.5, -0.5);
    ctx.closePath();
  };

  // Helper: trace V-notched forked tail fin
  const traceTail = () => {
    ctx.beginPath();
    ctx.moveTo(-16, -2.5);
    ctx.quadraticCurveTo(-24, -10.5, -30.5, -11.8);
    ctx.quadraticCurveTo(-26.5, -3.5, -24.5, 0.2);
    ctx.quadraticCurveTo(-26.5, 4.0, -30.5, 11.8);
    ctx.quadraticCurveTo(-24, 10.4, -16, 2.8);
    ctx.closePath();
  };

  // Helper: trace dorsal fin (top) & ventral fin (bottom)
  const traceDorsal = () => {
    ctx.beginPath();
    ctx.moveTo(-1.5, -8.8);
    ctx.quadraticCurveTo(-6.5, -15.5, -11.5, -11.5);
    ctx.quadraticCurveTo(-10.5, -8.5, -9.0, -7.2);
    ctx.closePath();
  };

  const traceVentral = () => {
    ctx.beginPath();
    ctx.moveTo(-3.5, 7.6);
    ctx.quadraticCurveTo(-7.2, 12.6, -11.2, 9.6);
    ctx.quadraticCurveTo(-10.0, 7.0, -8.8, 6.2);
    ctx.closePath();
  };

  // Progressive scalloped bite cutoff X coordinate (eats from head right-to-left)
  // b=0 -> x>24 (intact), b=0.48 -> x~2 (head gone), b=0.82 -> x~-12 (rear stub + bones), b=0.95 -> tail only
  const cutX = 24 - b * 41.5;

  // Exposed white fishbone spine + ribs sticking right out of the bitten edge during mid-bite
  const drawExposedBones = (fromX, len) => {
    if (len <= 2) return;
    const toX = fromX + len;
    ctx.save();
    ctx.lineCap = 'round';
    ctx.lineJoin = 'round';
    // Sticker halo behind bones
    ctx.strokeStyle = '#ffffff';
    ctx.lineWidth = 5.4;
    ctx.beginPath();
    ctx.moveTo(fromX - 1.5, 0);
    ctx.lineTo(toX, 0);
    const ribCount = len > 9 ? 2 : 1;
    for (let i = 0; i < ribCount; i++) {
      const rx = fromX + 3.8 + i * 5.2;
      if (rx < toX - 1.0) {
        ctx.moveTo(rx, -4.8 + i * 0.5);
        ctx.lineTo(rx - 0.8, 4.6 - i * 0.5);
      }
    }
    ctx.stroke();

    // Umber crisp bone outline
    ctx.strokeStyle = '#6b4d32';
    ctx.lineWidth = 3.2;
    ctx.stroke();

    // Ivory bone core
    ctx.strokeStyle = '#fffaf0';
    ctx.lineWidth = 1.7;
    ctx.stroke();
    ctx.restore();
  };

  const drawRemainingFish = (withStickerOutline) => {
    ctx.save();
    // Clip to uneaten left portion with cute scalloped tooth marks along cutX
    if (b > 0.08) {
      ctx.beginPath();
      ctx.moveTo(-42, -24);
      ctx.lineTo(cutX + 1.5, -24);
      ctx.quadraticCurveTo(cutX - 4.2, -9.5, cutX + 1.8, -5.0);
      ctx.quadraticCurveTo(cutX - 4.8, 0.2, cutX + 1.5, 5.2);
      ctx.quadraticCurveTo(cutX - 4.2, 9.8, cutX + 1.5, 24);
      ctx.lineTo(-42, 24);
      ctx.closePath();
      ctx.clip();
    }

    if (withStickerOutline) {
      ctx.lineJoin = 'round';
      ctx.strokeStyle = '#ffffff';
      ctx.lineWidth = 5.2;
      traceTail(); ctx.stroke();
      if (b < 0.84) {
        traceDorsal(); ctx.stroke();
        traceVentral(); ctx.stroke();
        traceBody(); ctx.stroke();
      }
      ctx.restore();
      return;
    }

    // 1. Forked tail fin with toasted amber gradient & 3 ray lines
    const tailGrad = ctx.createLinearGradient(-16, 0, -30.5, 0);
    tailGrad.addColorStop(0, '#c87228');
    tailGrad.addColorStop(0.65, '#9d4f16');
    tailGrad.addColorStop(1, '#7a380d');
    ctx.fillStyle = tailGrad;
    ctx.strokeStyle = '#3b2210';
    ctx.lineWidth = 2.0;
    ctx.lineJoin = 'round';
    traceTail();
    ctx.fill();
    ctx.stroke();

    ctx.strokeStyle = 'rgba(248, 210, 148, 0.52)';
    ctx.lineWidth = 1.05;
    ctx.lineCap = 'round';
    ctx.beginPath();
    ctx.moveTo(-19, -2.5); ctx.lineTo(-27.2, -7.8);
    ctx.moveTo(-19, 0.2); ctx.lineTo(-23.2, 0.2);
    ctx.moveTo(-19, 2.8); ctx.lineTo(-27.2, 7.6);
    ctx.stroke();

    if (b < 0.86) {
      // 2. Dorsal & ventral fins
      ctx.fillStyle = '#ba6520';
      ctx.strokeStyle = '#3b2210';
      ctx.lineWidth = 1.8;
      traceDorsal(); ctx.fill(); ctx.stroke();
      traceVentral(); ctx.fill(); ctx.stroke();

      // 3. Two-tone savory roasted body gradient (golden-amber back -> warm creamy belly)
      const bodyGrad = ctx.createLinearGradient(0, -10.5, 0, 9.5);
      bodyGrad.addColorStop(0.0, '#b9601a');
      bodyGrad.addColorStop(0.32, '#e2923c');
      bodyGrad.addColorStop(0.66, '#f6d79c');
      bodyGrad.addColorStop(1.0, '#fff3d4');
      ctx.fillStyle = bodyGrad;
      ctx.strokeStyle = '#3b2210';
      ctx.lineWidth = 2.1;
      traceBody();
      ctx.fill();
      ctx.stroke();

      // Clip interior textures to body
      ctx.save();
      traceBody();
      ctx.clip();

      // Glossy roasted back highlight ridge
      ctx.strokeStyle = 'rgba(255, 240, 200, 0.62)';
      ctx.lineWidth = 2.2;
      ctx.lineCap = 'round';
      ctx.beginPath();
      ctx.moveTo(14, -5.2);
      ctx.quadraticCurveTo(2, -7.8, -11, -3.8);
      ctx.stroke();

      // Subtle roasted rib/grill curves along flank
      ctx.strokeStyle = 'rgba(138, 66, 18, 0.42)';
      ctx.lineWidth = 1.35;
      for (const rx of [4.5, -1.2, -6.8, -12.2]) {
        ctx.beginPath();
        ctx.moveTo(rx + 1.5, -6.4);
        ctx.quadraticCurveTo(rx - 1.8, -0.4, rx + 0.6, 5.2);
        ctx.stroke();
      }

      // Gill-cover arc & cute side pectoral fin near head
      ctx.strokeStyle = 'rgba(78, 38, 12, 0.72)';
      ctx.lineWidth = 1.5;
      ctx.beginPath();
      ctx.arc(9.8, 0.2, 5.4, Math.PI * 0.68, Math.PI * 1.34);
      ctx.stroke();

      ctx.fillStyle = '#d98332';
      ctx.strokeStyle = '#3b2210';
      ctx.lineWidth = 1.25;
      ctx.beginPath();
      ctx.moveTo(8.5, 1.8);
      ctx.quadraticCurveTo(2.5, 5.8, 0.8, 2.2);
      ctx.quadraticCurveTo(4.0, 0.2, 8.5, 1.8);
      ctx.closePath();
      ctx.fill();
      ctx.stroke();

      // Glossy dark eye with crisp white catchlight & tiny mouth notch
      ctx.fillStyle = '#2d1a0d';
      ctx.beginPath();
      ctx.arc(15.2, -2.0, 2.45, 0, Math.PI * 2);
      ctx.fill();
      ctx.fillStyle = '#ffffff';
      ctx.beginPath();
      ctx.arc(16.0, -2.8, 0.95, 0, Math.PI * 2);
      ctx.fill();

      ctx.strokeStyle = '#3b2210';
      ctx.lineWidth = 1.4;
      ctx.beginPath();
      ctx.moveTo(22.2, -0.4);
      ctx.lineTo(18.8, 1.3);
      ctx.stroke();

      ctx.restore();

      // Pale creamy exposed meat rim right along the bitten edge
      if (b > 0.12 && b < 0.86) {
        ctx.strokeStyle = '#fff5dc';
        ctx.lineWidth = 2.6;
        ctx.lineCap = 'round';
        ctx.beginPath();
        ctx.moveTo(cutX + 0.5, -5.8);
        ctx.quadraticCurveTo(cutX - 2.6, 0.0, cutX + 0.5, 5.8);
        ctx.stroke();
      }
    }

    ctx.restore();
  };

  // Draw crisp exposed white fishbone spine when half-eaten (before the final tail gulp)
  if (b >= 0.44 && b < 0.92) {
    const boneLen = b < 0.80 ? 11.5 : 11.5 * (1 - (b - 0.80) / 0.12);
    drawExposedBones(cutX - 1.5, boneLen);
  }

  // Layer 1: white sticker outline, Layer 2: full hand-crafted fish artwork
  drawRemainingFish(true);
  drawRemainingFish(false);

  // Flying golden toasted crumbs while being eaten
  if (showCrumbs && b > 0.08 && b < 0.96) {
    for (let i = 0; i < 4; i++) {
      const a = timeSec * 7.5 + i * 1.58;
      const dist = 10 + ((timeSec * 4.0 + i * 0.35) % 1) * 10;
      const cx = Math.min(18, cutX + 4) + Math.cos(a) * dist * 0.7;
      const cy = 4 + Math.sin(a) * dist * 0.5;
      ctx.fillStyle = i % 2 === 0 ? '#fde68a' : '#e59a4d';
      ctx.strokeStyle = '#3b2210';
      ctx.lineWidth = 0.8;
      ctx.beginPath();
      ctx.arc(cx, cy, i % 2 === 0 ? 2.2 : 1.7, 0, Math.PI * 2);
      ctx.fill();
      ctx.stroke();
    }
  }

  ctx.restore();
}
