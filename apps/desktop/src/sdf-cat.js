// Clean-room WebGL2 3D Smooth-Min SDF Raymarched Cat Renderer.
// Local cat space: +X forward (nose), +Y right (cat's right side), +Z up (ground z = 0).
import { drawDetailedFish } from './fish-art.js';

export const COATS = {
  black: {
    body: [0.045, 0.042, 0.052],
    shade: [0.025, 0.023, 0.030],
    crease: [0.30, 0.28, 0.34],
    earInner: [0.27, 0.21, 0.24],
    eye: [0.96, 0.77, 0.22],
    pupil: [0.04, 0.035, 0.045],
    nose: [0.32, 0.26, 0.29],
    mouth: [0.85, 0.39, 0.46],
    belly: [0.045, 0.042, 0.052],
    socks: [0.045, 0.042, 0.052],
    stripes: [0.045, 0.042, 0.052],
    isDark: 1.0,
    styleFlag: 0, // 0=solid, 1=tabby, 2=tuxedo, 3=calico
    headRadii: [0.242, 0.272, 0.232],
    bodyScale: [1.0, 1.0, 1.0],
    legScale: 1.0,
    legDrop: 0.0,
    earScale: 1.0,
    tailScale: 1.0,
    baseLid: 0.0,
    baseBrow: 0.0,
    basePitch: 0.0,
  },
  orange: {
    body: [0.91, 0.56, 0.24],
    shade: [0.76, 0.42, 0.14],
    crease: [0.58, 0.28, 0.08],
    earInner: [0.95, 0.70, 0.63],
    eye: [0.25, 0.68, 0.48],
    pupil: [0.06, 0.11, 0.08],
    nose: [0.86, 0.46, 0.42],
    mouth: [0.79, 0.35, 0.36],
    belly: [0.99, 0.89, 0.76],
    socks: [0.99, 0.94, 0.87],
    stripes: [0.68, 0.32, 0.07],
    isDark: 0.0,
    styleFlag: 1,
    headRadii: [0.252, 0.298, 0.240],
    bodyScale: [1.16, 1.22, 1.15],
    legScale: 1.12,
    legDrop: -0.028,
    earScale: 0.90,
    tailScale: 1.18,
    baseLid: 0.08,
    baseBrow: -0.08,
    basePitch: -0.03,
  },
  tuxedo: {
    body: [0.055, 0.055, 0.068],
    shade: [0.03, 0.03, 0.04],
    crease: [0.32, 0.31, 0.38],
    earInner: [0.32, 0.25, 0.29],
    eye: [0.43, 0.80, 0.37],
    pupil: [0.04, 0.08, 0.04],
    nose: [0.88, 0.60, 0.64],
    mouth: [0.85, 0.41, 0.48],
    belly: [0.97, 0.96, 0.94],
    socks: [0.97, 0.96, 0.94],
    stripes: [0.055, 0.055, 0.068],
    isDark: 1.0,
    styleFlag: 2,
    headRadii: [0.240, 0.266, 0.232],
    bodyScale: [0.96, 0.94, 0.96],
    legScale: 0.95,
    legDrop: 0.008,
    earScale: 1.07,
    tailScale: 0.94,
    baseLid: 0.0,
    baseBrow: 0.0,
    basePitch: 0.03,
  },
  white: {
    body: [0.96, 0.95, 0.92],
    shade: [0.89, 0.87, 0.85],
    crease: [0.68, 0.65, 0.62],
    earInner: [0.98, 0.72, 0.78],
    eye: [0.32, 0.64, 0.92],
    pupil: [0.05, 0.11, 0.18],
    nose: [0.96, 0.66, 0.72],
    mouth: [0.88, 0.46, 0.52],
    belly: [1.0, 1.0, 1.0],
    socks: [0.96, 0.95, 0.92],
    stripes: [0.96, 0.95, 0.92],
    isDark: 0.0,
    styleFlag: 0,
    headRadii: [0.236, 0.262, 0.228],
    bodyScale: [0.95, 0.95, 0.96],
    legScale: 0.95,
    legDrop: 0.0,
    earScale: 1.03,
    tailScale: 1.15,
    baseLid: 0.0,
    baseBrow: -0.05,
    basePitch: 0.02,
  },
  calico: {
    body: [0.97, 0.95, 0.91],
    shade: [0.87, 0.83, 0.78],
    crease: [0.66, 0.62, 0.58],
    earInner: [0.95, 0.68, 0.72],
    eye: [0.92, 0.71, 0.18],
    pupil: [0.08, 0.06, 0.04],
    nose: [0.90, 0.55, 0.60],
    mouth: [0.85, 0.42, 0.48],
    belly: [1.0, 1.0, 1.0],
    socks: [0.97, 0.95, 0.91],
    stripes: [0.89, 0.50, 0.18],
    isDark: 0.0,
    styleFlag: 3,
    headRadii: [0.232, 0.258, 0.224],
    bodyScale: [0.92, 0.91, 0.93],
    legScale: 0.93,
    legDrop: -0.008,
    earScale: 0.98,
    tailScale: 0.96,
    baseLid: 0.06,
    baseBrow: 0.14,
    basePitch: 0.06,
  },
};

export const EYE_COLORS = {
  gold:   { l: [0.96, 0.77, 0.22], r: [0.96, 0.77, 0.22] },
  green:  { l: [0.28, 0.78, 0.44], r: [0.28, 0.78, 0.44] },
  blue:   { l: [0.30, 0.66, 0.96], r: [0.30, 0.66, 0.96] },
  pink:   { l: [0.96, 0.54, 0.72], r: [0.96, 0.54, 0.72] },
  violet: { l: [0.70, 0.50, 0.96], r: [0.70, 0.50, 0.96] },
  odd:    { l: [0.30, 0.68, 0.98], r: [0.98, 0.78, 0.20] },
};

export const EXPRESSIONS = {
  neutral:   { eyeMode: -1, upperLid: 0.0,  browTilt: 0.0,   pupilScale: 1.00, earFold: 0.0,  earSwivel: [0.0, 0.0],   headRoll: 0.0,   headPitch: 0.0,   mouthMode: 0, blush: 0.0 },
  happy:     { eyeMode: 2,  upperLid: 0.0,  browTilt: 0.0,   pupilScale: 1.00, earFold: 0.0,  earSwivel: [0.08, 0.08], headRoll: 0.05,  headPitch: 0.04,  mouthMode: 0, blush: 0.34 },
  curious:   { eyeMode: 0,  upperLid: 0.0,  browTilt: 0.0,   pupilScale: 1.18, earFold: 0.0,  earSwivel: [-0.22, 0.28],headRoll: 0.14,  headPitch: 0.05,  mouthMode: 0, blush: 0.0 },
  smug:      { eyeMode: 0,  upperLid: 0.44, browTilt: 0.15,  pupilScale: 0.78, earFold: 0.12, earSwivel: [0.0, 0.0],   headRoll: -0.06, headPitch: 0.12,  mouthMode: 0, blush: 0.0 },
  confused:  { eyeMode: 0,  upperLid: 0.08, browTilt: -0.25, pupilScale: 1.10, earFold: 0.10, earSwivel: [0.30, -0.18],headRoll: 0.20,  headPitch: 0.02,  mouthMode: 2, blush: 0.0 },
  angry:     { eyeMode: 0,  upperLid: 0.32, browTilt: 0.95,  pupilScale: 0.60, earFold: 0.78, earSwivel: [0.0, 0.0],   headRoll: 0.0,   headPitch: -0.10, mouthMode: 0, blush: 0.0 },
  scared:    { eyeMode: 0,  upperLid: 0.0,  browTilt: -0.55, pupilScale: 0.56, earFold: 0.90, earSwivel: [0.0, 0.0],   headRoll: 0.0,   headPitch: -0.06, mouthMode: 2, blush: 0.0 },
  surprised: { eyeMode: 0,  upperLid: 0.0,  browTilt: 0.0,   pupilScale: 1.24, earFold: 0.0,  earSwivel: [0.0, 0.0],   headRoll: 0.0,   headPitch: 0.10,  mouthMode: 2, blush: 0.0 },
  sleepy:    { eyeMode: 0,  upperLid: 0.62, browTilt: -0.15, pupilScale: 0.92, earFold: 0.30, earSwivel: [0.0, 0.0],   headRoll: 0.06,  headPitch: -0.12, mouthMode: 0, blush: 0.0 },
  cuddly:    { eyeMode: 0,  upperLid: 0.12, browTilt: -0.45, pupilScale: 1.24, earFold: 0.16, earSwivel: [0.10, 0.10], headRoll: 0.14,  headPitch: 0.06,  mouthMode: 0, blush: 0.40 },
};

const DIR8_TO_HEADING = [-2.35, -1.57, -0.78, 3.14, 0.0, 2.35, 1.57, 0.78];

const ELEV = 0.46; // ~26.4 deg
const COS_E = Math.cos(ELEV);
const SIN_E = Math.sin(ELEV);
const CAM_TARGET = [0.0, 0.0, 0.39];
const CAM_SPAN = 0.84;

const VERT_SRC = `#version 300 es
in vec2 aPos;
void main() {
  gl_Position = vec4(aPos, 0.0, 1.0);
}`;

const FRAG_SRC = `precision highp float;

out vec4 fragColor;

uniform vec2 uRes;
uniform int uZero;
uniform float uHeading;
uniform float uPhase;
uniform int uEyeMode;       // 0=open, 1=blink, 2=happy, 3=sleep, 4=dizzy
uniform float uMouthOpen;
uniform int uMouthMode;     // 0=clean none, 1=open meow w/ fangs, 2=tiny 'o'
uniform float uUpperLid;    // 0..0.75 solid-coat curved eyelid cover
uniform float uBrowTilt;    // -1..1 (positive=angry V, negative=soft worried/cuddly)
uniform float uPupilScale;  // 0.52..1.30 dynamic pupil contraction/dilation
uniform float uBlush;       // 0..0.5 soft rosy cheeks
uniform vec2 uEarSwivel;    // x=left ear tip offset, y=right ear tip offset
uniform float uShowSpinner;
uniform int uCurledBall;
uniform float uBallSpin;
uniform int uPeekMode;
uniform int uHat;           // 0=none, 1=beret, 2=mini gold crown
uniform int uGlasses;       // 0=none, 1=gold glasses, 2=cool shades
uniform int uNeck;          // 0=none, 1=bowtie, 2=scarf
uniform int uClothes;       // 0=none, 1=striped sweater, 2=little red cape
uniform int uSocks;         // 0=none, 1=striped socks, 2=honey yellow boots
uniform vec4 uClothDyn;     // x=wind, y=sway, z=lift, w=wavePhase

uniform vec3 uRump;
uniform vec3 uMid;
uniform vec3 uChest;
uniform vec3 uRadii;        // rump, mid, chest radii
uniform vec3 uHead;
uniform vec3 uHeadRadii;
uniform float uEarScale;
uniform float uTailScale;
uniform mat3 uHeadInvRot;
uniform float uEarFold;

uniform vec3 uLegFL[3];
uniform vec3 uLegFR[3];
uniform vec3 uLegBL[3];
uniform vec3 uLegBR[3];
uniform vec4 uLegRadii;     // fl, fr, bl, br

uniform vec3 uTail[9];
uniform vec2 uShadowInfo;   // x=radiusX, y=radiusY

uniform vec3 uCoatBody;
uniform vec3 uCoatShade;
uniform vec3 uCoatCrease;
uniform vec3 uCoatEarInner;
uniform vec3 uCoatEye;
uniform vec3 uCoatEyeR;
uniform vec2 uEyeLook;
uniform float uGlowRim;
uniform vec3 uCoatPupil;
uniform vec3 uCoatNose;
uniform vec3 uCoatMouth;
uniform vec3 uCoatBelly;
uniform vec3 uCoatSocks;
uniform vec3 uCoatStripes;
uniform float uIsDark;
uniform int uStyleFlag;

const float COS_E = ${COS_E.toFixed(6)};
const float SIN_E = ${SIN_E.toFixed(6)};
const vec3 CAM_TARGET = vec3(0.0, 0.0, ${CAM_TARGET[2].toFixed(4)});
const float CAM_SPAN = ${CAM_SPAN.toFixed(4)};

float smin(float a, float b, float k) {
  float h = clamp(0.5 + 0.5 * (b - a) / k, 0.0, 1.0);
  return mix(b, a, h) - k * h * (1.0 - h);
}

float sdSphere(vec3 p, float r) {
  return length(p) - r;
}

float sdEllipsoid(vec3 p, vec3 r) {
  float k0 = length(p / r);
  float k1 = length(p / (r * r));
  return k0 * (k0 - 1.0) / max(k1, 1e-4);
}

float sdRoundCone(vec3 p, vec3 a, vec3 b, float r1, float r2) {
  vec3 pa = p - a;
  vec3 ba = b - a;
  float h = clamp(dot(pa, ba) / max(dot(ba, ba), 1e-6), 0.0, 1.0);
  return length(pa - ba * h) - mix(r1, r2, h);
}

float sdTorus(vec3 p, vec2 t) {
  vec2 q = vec2(length(p.yz) - t.x, p.x);
  return length(q) - t.y;
}

float sdCuteEar(vec3 hp, float side, float fold, float swivel) {
  float press = clamp((-swivel - 0.35) / 0.65, 0.0, 1.0);
  float sw = clamp(swivel, -0.35, 0.35);
  float ef = clamp(fold + press * 0.85, 0.0, 1.0);
  vec3 base = vec3(-0.012, side * (uHeadRadii.y * 0.50), uHeadRadii.z * 0.54 - fold * 0.026 - press * 0.022);
  vec3 tip = vec3(
    0.032 - fold * 0.068 - press * 0.050,
    side * (0.072 + fold * 0.095 + press * 0.095) + sw * 0.060,
    0.265 - fold * 0.092 - press * 0.115
  ) * uEarScale;
  vec3 q = hp - base;
  float len = length(tip);
  vec3 ax = tip / max(len, 1e-4);
  vec3 refFwd = vec3(1.0, side * 0.22 - sw * 0.35, 0.0);
  vec3 fwd = normalize(refFwd - ax * dot(refFwd, ax));
  vec3 lat = cross(ax, fwd);
  float ez = dot(q, ax);
  float h = clamp(ez / max(len, 1e-4), 0.0, 1.0);
  float arch = -0.014 * sin(h * 3.1415926) * (1.0 - 0.5 * ef);
  vec3 eq = vec3((dot(q, fwd) - arch) * 1.36, dot(q, lat), ez);
  float r = mix(0.102, 0.028, pow(h, 0.88)) * uEarScale;
  float d = length(vec3(eq.x, eq.y, eq.z - h * len)) - r;
  return d / 1.36;
}

vec3 toLocal(vec3 wp) {
  float ch = cos(-uHeading);
  float sh = sin(-uHeading);
  return vec3(wp.x * ch - wp.y * sh, wp.x * sh + wp.y * ch, wp.z);
}

// Tail-root local frame helper (ready for future tail-mounted cosmetics)
vec3 toTailLocal(vec3 p) {
  vec3 tUp = normalize(uTail[1] - uTail[0]);
  vec3 rawRight = cross(tUp, vec3(1.0, 0.0, 0.0));
  vec3 tRight = length(rawRight) > 0.15 ? normalize(rawRight) : vec3(0.0, 1.0, 0.0);
  vec3 tFwd = normalize(cross(tRight, tUp));
  vec3 rel = p - uTail[0];
  return vec3(dot(rel, tFwd), dot(rel, tRight), dot(rel, tUp));
}

float sdLegSock(vec3 p, vec3 knee, vec3 paw, float rLeg, float startFrac, float extraR) {
  vec3 top = mix(knee, paw, startFrac);
  vec3 cuffEnd = mix(knee, paw, startFrac + 0.11);
  float body = sdRoundCone(p, top, paw, rLeg * 0.94 + extraR, rLeg * 1.00 + extraR);
  float cuff = sdRoundCone(p, top, cuffEnd, rLeg * 0.95 + extraR + 0.009, rLeg * 0.95 + extraR + 0.006);
  return smin(body, cuff, 0.008);
}

float sdLegBoot(vec3 p, vec3 knee, vec3 paw, float rLeg) {
  vec3 top = mix(knee, paw, 0.28);
  vec3 rimEnd = mix(knee, paw, 0.38);
  float shaft = sdRoundCone(p, top, paw, rLeg * 0.94 + 0.013, rLeg * 1.00 + 0.013);
  float cuff = sdRoundCone(p, top, rimEnd, rLeg * 0.94 + 0.020, rLeg * 0.94 + 0.018);
  float toe = sdSphere(p - (paw + vec3(0.026, 0.0, -0.005)), rLeg * 0.95 + 0.012);
  return smin(smin(shaft, cuff, 0.008), toe, 0.014);
}

float segParam(vec3 p, vec3 a, vec3 b) {
  vec3 ba = b - a;
  return clamp(dot(p - a, ba) / max(dot(ba, ba), 1e-6), 0.0, 1.0);
}

struct Hit {
  float d;
  float mat;       // 0=cat, 1=beret, 2=gold, 3=bowtie, 4=scarf, 5=shades, 6=sweater, 7=cape, 8=socks, 9=boots
  float dBody;
  float dHead;
  float dLegs;
  float dEars;
  float dTail;
  float minLegZ;
};

Hit mapScene(vec3 wp) {
  vec3 p = toLocal(wp);
  Hit h;
  h.mat = 0.0;
  h.minLegZ = 1.0;

  if (uCurledBall == 1) {
    vec3 bc = vec3(0.0, 0.0, 0.30);
    vec3 bp = p - bc;
    float cs = cos(uBallSpin);
    float sn = sin(uBallSpin);
    // Spin forward/backward around Y so the face tumbles cleanly while keeping a cute curled silhouette.
    vec3 rp = vec3(bp.x * cs + bp.z * sn, bp.y, -bp.x * sn + bp.z * cs);
    float ball = sdEllipsoid(rp, vec3(0.28, 0.25, 0.255));
    float earL = sdRoundCone(rp, vec3(0.04, -0.14, 0.14), vec3(0.11, -0.19, 0.36), 0.092, 0.022);
    float earR = sdRoundCone(rp, vec3(0.04,  0.14, 0.14), vec3(0.11,  0.19, 0.36), 0.092, 0.022);
    float pawL = sdSphere(rp - vec3(0.21, -0.11, -0.13), 0.068);
    float pawR = sdSphere(rp - vec3(0.21,  0.11, -0.13), 0.068);
    float pawBL = sdSphere(rp - vec3(-0.18, -0.12, -0.14), 0.062);
    float pawBR = sdSphere(rp - vec3(-0.18,  0.12, -0.14), 0.062);
    float dTailBall = sdRoundCone(rp, vec3(-0.22, 0.05, -0.02), vec3(-0.14, 0.20, 0.14), 0.046, 0.034);
    float d = smin(ball, earL, 0.036);
    d = smin(d, earR, 0.036);
    d = smin(d, pawL, 0.026);
    d = smin(d, pawR, 0.026);
    d = smin(d, pawBL, 0.024);
    d = smin(d, pawBR, 0.024);
    d = smin(d, dTailBall, 0.042);
    h.d = d;
    h.dBody = ball;
    h.dHead = ball;
    h.dLegs = min(min(pawL, pawR), min(pawBL, pawBR));
    h.dEars = min(earL, earR);
    h.dTail = dTailBall;
    return h;
  }

  // Spine (smooth fused torso)
  float dB1 = sdRoundCone(p, uRump, uMid, uRadii.x, uRadii.y);
  float dB2 = sdRoundCone(p, uMid, uChest, uRadii.y, uRadii.z);
  float dBody = smin(dB1, dB2, 0.12);

  // 4 articulated legs (each 2 smooth tapered capsules)
  float dFL = smin(
    sdRoundCone(p, uLegFL[0], uLegFL[1], uLegRadii.x * 1.12, uLegRadii.x * 0.92),
    sdRoundCone(p, uLegFL[1], uLegFL[2], uLegRadii.x * 0.92, uLegRadii.x * 0.98),
    0.03
  );
  float dFR = smin(
    sdRoundCone(p, uLegFR[0], uLegFR[1], uLegRadii.y * 1.12, uLegRadii.y * 0.92),
    sdRoundCone(p, uLegFR[1], uLegFR[2], uLegRadii.y * 0.92, uLegRadii.y * 0.98),
    0.03
  );
  float dBL = smin(
    sdRoundCone(p, uLegBL[0], uLegBL[1], uLegRadii.z * 1.18, uLegRadii.z * 0.90),
    sdRoundCone(p, uLegBL[1], uLegBL[2], uLegRadii.z * 0.90, uLegRadii.z * 0.98),
    0.03
  );
  float dBR = smin(
    sdRoundCone(p, uLegBR[0], uLegBR[1], uLegRadii.w * 1.18, uLegRadii.w * 0.90),
    sdRoundCone(p, uLegBR[1], uLegBR[2], uLegRadii.w * 0.90, uLegRadii.w * 0.98),
    0.03
  );
  float dLegs = uPeekMode == 1 ? min(dFL, dFR) : min(min(dFL, dFR), min(dBL, dBR));
  h.minLegZ = p.z - min(min(uLegFL[2].z, uLegFR[2].z), min(uLegBL[2].z, uLegBR[2].z));

  // Smooth 8-segment Catmull-Rom spline tail (min avoids sausage joint bulges)
  float dTail = 10.0;
  if (uPeekMode == 0) {
    for (int i = min(uZero, 0); i < 8; i++) {
      float t0 = float(i) / 8.0;
      float t1 = float(i + 1) / 8.0;
      float r0 = mix(0.049, 0.036, pow(t0, 0.85)) * uTailScale;
      float r1 = mix(0.049, 0.036, pow(t1, 0.85)) * uTailScale;
      dTail = min(dTail, sdRoundCone(p, uTail[i], uTail[i + 1], r0, r1));
    }
  }

  // Head + sleek feline-proportioned ears blended seamlessly into the round skull
  vec3 hp = uHeadInvRot * (p - uHead);
  float dHead = sdEllipsoid(hp, uHeadRadii);
  float earL = sdCuteEar(hp, -1.0, uEarFold, uEarSwivel.x);
  float earR = sdCuteEar(hp,  1.0, uEarFold, uEarSwivel.y);
  float dEars = min(earL, earR);
  float dHeadFull = smin(dHead, dEars, 0.048);

  float dCat;
  if (uPeekMode == 1) {
    // Clip lower body cleanly along the window ledge plane so only head, ears & front paws peek over.
    dBody = max(dBody, -(p.z - 0.02));
    dCat = smin(dBody, dLegs, 0.030);
    dCat = smin(dCat, dHeadFull, 0.038);
  } else {
    float dTorsoLegs = smin(dBody, dLegs, 0.036);
    float dTorsoHead = smin(dBody, dHeadFull, 0.042);
    dCat = min(smin(dTorsoLegs, dHeadFull, 0.016), dTorsoHead);
    dCat = smin(dCat, dTail, 0.036);
  }

  h.d = dCat;
  h.dBody = dBody;
  h.dHead = dHead;
  h.dLegs = dLegs;
  h.dEars = dEars;
  h.dTail = dTail;

  // Standardized 6-anchor outfit frames (Head Top, Face, Neck, Spine/Torso, Per-Leg Limbs, Tail Root)
#ifdef USE_OUTFITS
  if (uHat + uGlasses + uNeck + uClothes + uSocks > 0) {
    vec3 hpm = vec3(hp.x, abs(hp.y), hp.z);
    // 1) Head Top & 2) Face anchors (in head-local hp, mirrored Y for symmetric items)
    if (uHat == 1) {
      vec3 bp0 = hp - vec3(-0.005, 0.024, uHeadRadii.z + 0.004);
      vec3 bp = vec3(bp0.x, bp0.y * 0.966 + bp0.z * 0.259, -bp0.y * 0.259 + bp0.z * 0.966);
      float dome = sdEllipsoid(bp - vec3(0.0, 0.0, 0.012), vec3(uHeadRadii.x * 0.78, uHeadRadii.y * 0.78, 0.068));
      float band = sdTorus(vec3(bp.z + 0.020, bp.x, bp.y), vec2(uHeadRadii.y * 0.54, 0.020));
      float stem = sdRoundCone(bp, vec3(0.0, 0.0, 0.072), vec3(-0.014, 0.012, 0.112), 0.014, 0.010);
      float dBeret = smin(smin(dome, band, 0.012), stem, 0.010);
      if (dBeret < h.d) { h.d = dBeret; h.mat = 1.0; }
    } else if (uHat == 2) {
      vec3 cp = hp - vec3(0.008, 0.0, uHeadRadii.z - 0.004);
      vec3 cpm = vec3(cp.x, abs(cp.y), cp.z);
      float ringLo = sdTorus(vec3(cpm.z - 0.016, cpm.x, cpm.y), vec2(0.074, 0.014));
      float ringHi = sdTorus(vec3(cpm.z - 0.034, cpm.x, cpm.y), vec2(0.074, 0.012));
      float pF = sdRoundCone(cpm, vec3(0.074, 0.0, 0.036), vec3(0.088, 0.0, 0.118), 0.018, 0.006);
      float pSF = sdRoundCone(cpm, vec3(0.028, 0.069, 0.036), vec3(0.033, 0.082, 0.106), 0.016, 0.005);
      float pSR = sdRoundCone(cpm, vec3(-0.058, 0.046, 0.036), vec3(-0.069, 0.054, 0.098), 0.015, 0.005);
      float bF = sdSphere(cpm - vec3(0.088, 0.0, 0.123), 0.012);
      float bSF = sdSphere(cpm - vec3(0.033, 0.082, 0.111), 0.011);
      float bSR = sdSphere(cpm - vec3(-0.069, 0.054, 0.103), 0.010);
      float dCrown = min(min(min(ringLo, ringHi), pF), min(min(pSF, pSR), min(bF, min(bSF, bSR))));
      if (dCrown < h.d) { h.d = dCrown; h.mat = 2.0; }
      float ruby = sdSphere(cp - vec3(0.088, 0.0, 0.025), 0.015);
      if (ruby < h.d) { h.d = ruby; h.mat = 1.0; }
    }

    if (uGlasses == 1) {
      float gX = uHeadRadii.x - 0.016;
      float gS = sdTorus(hpm - vec3(gX, 0.110, 0.015), vec2(0.082, 0.0085));
      float bridge = sdRoundCone(hpm, vec3(uHeadRadii.x - 0.004, 0.0, 0.022), vec3(uHeadRadii.x - 0.006, 0.028, 0.018), 0.0075, 0.0075);
      float arm = sdRoundCone(hpm, vec3(gX - 0.006, 0.188, 0.022), vec3(-0.02, uHeadRadii.y * 0.94, 0.042), 0.007, 0.006);
      float dG = min(min(gS, bridge), arm);
      if (dG < h.d) { h.d = dG; h.mat = 2.0; }
    } else if (uGlasses == 2) {
      float sX = uHeadRadii.x - 0.012;
      vec3 lp = hpm - vec3(sX, 0.108, 0.010);
      lp.y -= lp.z * 0.18;
      float lens = sdEllipsoid(lp, vec3(0.018, 0.086, 0.058));
      float brow = sdRoundCone(hpm, vec3(sX + 0.010, 0.0, 0.054), vec3(sX + 0.010, 0.182, 0.058), 0.013, 0.013);
      float arm = sdRoundCone(hpm, vec3(sX - 0.004, 0.186, 0.048), vec3(-0.02, uHeadRadii.y * 0.94, 0.050), 0.010, 0.008);
      float dShades = min(smin(lens, brow, 0.009), arm);
      if (dShades < h.d) { h.d = dShades; h.mat = 5.0; }
    }

    // 3) Neck anchor frame oriented along true neck axis (uChest -> uHead)
    vec3 np = vec3(0.0);
    if (uNeck > 0 || (uPeekMode == 0 && uClothes > 0)) {
      vec3 nUp = normalize(uHead - uChest);
      vec3 neckOrigin = mix(uChest, uHead, 0.30);
      vec3 refFwd = normalize(mix(vec3(1.0, 0.0, 0.0), normalize(uChest - uRump), 0.45));
      vec3 rawNR = cross(nUp, refFwd);
      vec3 nRight = length(rawNR) > 0.15 ? normalize(rawNR) : vec3(0.0, 1.0, 0.0);
      vec3 nFwd = normalize(cross(nRight, nUp));
      np = vec3(dot(p - neckOrigin, nFwd), dot(p - neckOrigin, nRight), dot(p - neckOrigin, nUp));
    }

    if (uNeck == 1) {
      float ribbon = sdTorus(vec3(np.z + 0.010, np.x, np.y), vec2(uRadii.z + 0.008, 0.013));
      vec3 bpm = vec3((np.x - (uRadii.z + 0.022)) * 1.55, abs(np.y), np.z + 0.010);
      float wing = sdRoundCone(bpm, vec3(0.0, 0.012, 0.0), vec3(0.0, 0.118, 0.016), 0.020, 0.052) / 1.55;
      float knot = sdEllipsoid(vec3(np.x - (uRadii.z + 0.024), np.y, np.z + 0.010), vec3(0.026, 0.032, 0.034));
      float dBow = min(ribbon, min(wing, knot));
      if (uPeekMode == 1) dBow = max(dBow, -(p.z - 0.02));
      if (dBow < h.d) { h.d = dBow; h.mat = 3.0; }
    } else if (uNeck == 2) {
      float wWind = uClothDyn.x;
      float wSway = uClothDyn.y;
      float wLift = uClothDyn.z;
      float wWave = uClothDyn.w;
      float scarfR = uRadii.z + 0.026;
      float collar = sdTorus(vec3(np.z + 0.004, np.x, np.y), vec2(scarfR, 0.044));
      float knot = sdSphere(np - vec3(scarfR + 0.014, 0.064, -0.008), 0.042);
      float flutter = sin(wWave) * wWind * 0.028;
      vec3 tip1 = vec3(
        scarfR + 0.056 - wWind * 0.125,
        0.098 + wSway * 0.075 + flutter,
        -0.155 + wLift * 0.60 + cos(wWave * 0.85) * wWind * 0.018
      );
      vec3 tip2 = vec3(
        scarfR + 0.036 - wWind * 0.095,
        0.028 + wSway * 0.058 - flutter * 0.7,
        -0.118 + wLift * 0.45 + sin(wWave * 0.90 + 1.0) * wWind * 0.015
      );
      float t1 = sdRoundCone(np, vec3(scarfR + 0.016, 0.062, -0.012), tip1, 0.033, 0.028);
      float t2 = sdRoundCone(np, vec3(scarfR + 0.008, 0.026, -0.012), tip2, 0.026, 0.022);
      float dScarf = smin(smin(collar, knot, 0.018), min(t1, t2), 0.014);
      if (uPeekMode == 1) dScarf = max(dScarf, -(p.z - 0.02));
      if (dScarf < h.d) { h.d = dScarf; h.mat = 4.0; }
    }

    // 4) Spine / Torso anchor frame along uRump -> uChest
    if (uPeekMode == 0 && uClothes > 0) {
      vec3 sFwd = normalize(uChest - uRump);
      vec3 rawSR = cross(vec3(0.0, 0.0, 1.0), sFwd);
      vec3 sRight = length(rawSR) > 0.15 ? normalize(rawSR) : vec3(0.0, 1.0, 0.0);
      vec3 sUp = normalize(cross(sFwd, sRight));
      if (uClothes == 1) {
        vec3 waistPt = mix(uRump, uMid, 0.38);
        float rWaist = mix(uRadii.x, uRadii.y, 0.38) + 0.017;
        float rMid = uRadii.y + 0.019;
        vec3 wp = p - waistPt;
        vec3 wq = vec3(dot(wp, sFwd), dot(wp, sRight), dot(wp, sUp));
        float hem = sdTorus(wq, vec2(rWaist, 0.018));
        float swCollar = sdTorus(vec3(np.z + 0.006, np.x, np.y), vec2(uRadii.z + 0.014, 0.024));
        float dSweater = smin(
          sdRoundCone(p, waistPt, uMid, rWaist, rMid),
          sdRoundCone(p, uMid, uChest, rMid, uRadii.z + 0.018),
          0.06
        );
        dSweater = smin(smin(dSweater, hem, 0.012), swCollar, 0.016);
        dSweater = max(dSweater, -(dHead - 0.014));
        if (dSweater < h.d) { h.d = dSweater; h.mat = 6.0; }
      } else if (uClothes == 2) {
        float wWind = uClothDyn.x;
        float wSway = uClothDyn.y;
        float wLift = uClothDyn.z;
        float wWave = uClothDyn.w;
        float spineLen = max(length(uChest - uRump) + 0.14 + wWind * 0.10, 0.1);
        float tBack = clamp(dot(uChest - p, sFwd) / spineLen, 0.0, 1.35);
        float amp = tBack * tBack;
        float waveZ = sin(tBack * 5.2 - wWave) * (0.012 + wWind * 0.044) * amp;
        float waveY = (wSway * 0.085 + sin(tBack * 4.4 - wWave * 0.85 + 1.1) * (0.008 + wWind * 0.028)) * amp;
        vec3 cpW = p - sUp * waveZ - sRight * waveY;
        vec3 capeStart = uChest + sUp * 0.022;
        vec3 capeMid = uMid + sUp * (0.034 + wLift * 0.45);
        vec3 capeEnd = uRump - sFwd * (0.14 + wWind * 0.12) + sUp * (0.048 + wLift * 1.10) + sRight * (wSway * 0.035);
        float capeCollar = sdTorus(vec3(np.z + 0.008, np.x, np.y), vec2(uRadii.z + 0.016, 0.026));
        float dCape = smin(
          sdRoundCone(cpW, capeEnd, capeMid, uRadii.x + 0.040 + wWind * 0.022, uRadii.y + 0.028),
          sdRoundCone(cpW, capeMid, capeStart, uRadii.y + 0.028, uRadii.z + 0.024),
          0.06
        );
        dCape = max(dCape, -(dot(cpW - mix(uMid, uRump, 0.40), sUp) + 0.012 - wLift * 0.55 * tBack));
        dCape = max(dCape, -dot(cpW - (uRump - sFwd * (0.08 + wWind * 0.11)), sFwd));
        dCape = dCape / 1.15;
        dCape = smin(dCape, capeCollar, 0.022);
        dCape = max(dCape, -(dHead - 0.010));
        if (dCape < h.d) { h.d = dCape; h.mat = 7.0; }
        float dClasp = sdSphere(np - vec3(uRadii.z + 0.034, 0.0, -0.004), 0.028);
        if (dClasp < h.d) { h.d = dClasp; h.mat = 2.0; }
      }
    }

    // 5) Per-Leg lower-limb anchors (tracks every moving/swatting/running paw independently)
    if (uSocks == 1) {
      float dSocks = min(
        sdLegSock(p, uLegFL[1], uLegFL[2], uLegRadii.x, 0.26, 0.008),
        sdLegSock(p, uLegFR[1], uLegFR[2], uLegRadii.y, 0.26, 0.008)
      );
      if (uPeekMode == 0) {
        dSocks = min(dSocks, min(
          sdLegSock(p, uLegBL[1], uLegBL[2], uLegRadii.z, 0.26, 0.008),
          sdLegSock(p, uLegBR[1], uLegBR[2], uLegRadii.w, 0.26, 0.008)
        ));
      }
      if (dSocks < h.d) { h.d = dSocks; h.mat = 8.0; }
    } else if (uSocks == 2) {
      float dBoots = min(
        sdLegBoot(p, uLegFL[1], uLegFL[2], uLegRadii.x),
        sdLegBoot(p, uLegFR[1], uLegFR[2], uLegRadii.y)
      );
      if (uPeekMode == 0) {
        dBoots = min(dBoots, min(
          sdLegBoot(p, uLegBL[1], uLegBL[2], uLegRadii.z),
          sdLegBoot(p, uLegBR[1], uLegBR[2], uLegRadii.w)
        ));
      }
      if (dBoots < h.d) { h.d = dBoots; h.mat = 9.0; }
    }
  }
#endif

  return h;
}

vec3 calcNormal(vec3 p) {
  vec3 n = vec3(0.0);
  for (int i = min(uZero, 0); i < 4; i++) {
    vec3 e = 0.5773 * (2.0 * vec3(float(((i + 3) >> 1) & 1), float((i >> 1) & 1), float(i & 1)) - 1.0);
    n += e * mapScene(p + 0.0022 * e).d;
  }
  return normalize(n);
}

vec3 shadeCat(vec3 wp, vec3 n, vec3 rd, Hit h) {
  vec3 p = toLocal(wp);
  vec3 hp = uHeadInvRot * (p - uHead);
  if (uCurledBall == 1) {
    vec3 bp = p - vec3(0.0, 0.0, 0.30);
    float cs = cos(uBallSpin);
    float sn = sin(uBallSpin);
    hp = vec3(bp.x * cs + bp.z * sn, bp.y, -bp.x * sn + bp.z * cs);
  }

  // Outfit materials
#ifdef USE_OUTFITS
  if (h.mat > 0.5) {
    vec3 lightO = normalize(vec3(0.45, 0.65, 0.72));
    float ndl = clamp(dot(n, lightO), 0.0, 1.0);
    float cel = smoothstep(0.15, 0.45, ndl);
    float spec = smoothstep(0.84, 0.94, dot(n, normalize(lightO - rd)));
    vec3 npS = vec3(0.0);
    if (uNeck > 0 || (uPeekMode == 0 && uClothes > 0)) {
      vec3 nUpS = normalize(uHead - uChest);
      vec3 neckOriginS = mix(uChest, uHead, 0.30);
      vec3 refFwdS = normalize(mix(vec3(1.0, 0.0, 0.0), normalize(uChest - uRump), 0.45));
      vec3 rawNRS = cross(nUpS, refFwdS);
      vec3 nRightS = length(rawNRS) > 0.15 ? normalize(rawNRS) : vec3(0.0, 1.0, 0.0);
      vec3 nFwdS = normalize(cross(nRightS, nUpS));
      npS = vec3(dot(p - neckOriginS, nFwdS), dot(p - neckOriginS, nRightS), dot(p - neckOriginS, nUpS));
    }
    if (h.mat < 1.5) {
      // Beret (tilted dome + deeper burgundy band/stem) OR crown front ruby jewel
      if (uHat == 2) {
        return mix(vec3(0.68, 0.08, 0.18), vec3(0.98, 0.24, 0.36), cel) + vec3(0.35) * spec;
      }
      vec3 bp0 = hp - vec3(-0.005, 0.024, uHeadRadii.z + 0.004);
      float bpz = -bp0.y * 0.259 + bp0.z * 0.966;
      if (bpz < -0.005 || bpz > 0.072) {
        return mix(vec3(0.44, 0.10, 0.18), vec3(0.64, 0.18, 0.28), cel);
      }
      return mix(vec3(0.62, 0.14, 0.23), vec3(0.88, 0.28, 0.39), cel);
    }
    if (h.mat < 2.5) {
      return mix(vec3(0.76, 0.56, 0.16), vec3(0.99, 0.84, 0.36), cel) + vec3(0.28) * spec; // gold metal
    }
    if (h.mat < 3.5) {
      // Pinched rose-pink bowtie with deeper center knot
      if (abs(npS.y) < 0.028) return mix(vec3(0.62, 0.18, 0.33), vec3(0.84, 0.34, 0.49), cel);
      return mix(vec3(0.78, 0.30, 0.45), vec3(0.97, 0.52, 0.66), cel);
    }
    if (h.mat < 4.5) {
      // Cozy sky-cobalt blue scarf with knit collar banding & tail-axis cream stripes
      float knit = sin(atan(npS.y, npS.x) * 18.0) * 0.03;
      vec3 blue = mix(vec3(0.18, 0.42, 0.72), vec3(0.36, 0.68, 0.96), cel) + knit;
      vec3 cream = mix(vec3(0.84, 0.82, 0.78), vec3(0.98, 0.96, 0.92), cel);
      float scarfRS = uRadii.z + 0.026;
      float tailDist = length(vec2(npS.x - (scarfRS + 0.012), npS.z + 0.012));
      if (npS.z < -0.035 && ((tailDist > 0.085 && tailDist < 0.105) || (tailDist > 0.118 && tailDist < 0.135))) {
        return cream;
      }
      return blue;
    }
    if (h.mat < 5.5) {
      // Cool wayfarer shades with deep slate-teal gloss & twin parallel diagonal glints
      vec3 baseLens = mix(vec3(0.06, 0.10, 0.15), vec3(0.14, 0.22, 0.30), cel);
      float ly = abs(hp.y) - 0.108;
      float gCoord = ly * 0.72 + (hp.z - 0.010) * 0.70;
      float g1 = abs(gCoord - 0.012);
      float g2 = abs(gCoord + 0.026);
      if (hp.x > uHeadRadii.x - 0.008 && hp.z < 0.048 && (g1 < 0.011 || g2 < 0.006)) {
        baseLens = mix(baseLens, vec3(0.92, 0.97, 1.0), g1 < 0.011 ? 0.82 : 0.62);
      }
      return baseLens + vec3(0.16) * spec;
    }
    if (h.mat < 6.5) {
      // Warm oatmeal-cream knit sweater with ribbed collar/hem & two crimson chest stripes
      float tSpine = segParam(p, mix(uRump, uMid, 0.38), uChest);
      float rib = sin(tSpine * 42.0) * 0.022;
      vec3 cream = mix(vec3(0.82, 0.76, 0.66), vec3(0.96, 0.92, 0.84), cel) + rib;
      vec3 oatRib = mix(vec3(0.70, 0.62, 0.51), vec3(0.86, 0.78, 0.67), cel) + rib * 1.4;
      vec3 crimson = mix(vec3(0.62, 0.16, 0.19), vec3(0.86, 0.27, 0.29), cel) + rib;
      if (tSpine < 0.14 || tSpine > 0.86) return oatRib;
      if ((tSpine > 0.32 && tSpine < 0.44) || (tSpine > 0.56 && tSpine < 0.68)) return crimson;
      return cream;
    }
    if (h.mat < 7.5) {
      // Royal little red cape with waving gold hem piping & traveling silk fold ripples
      float wWind = uClothDyn.x;
      float wSway = uClothDyn.y;
      float wLift = uClothDyn.z;
      float wWave = uClothDyn.w;
      vec3 sFwdS = normalize(uChest - uRump);
      vec3 rawSRS = cross(vec3(0.0, 0.0, 1.0), sFwdS);
      vec3 sRightS = length(rawSRS) > 0.15 ? normalize(rawSRS) : vec3(0.0, 1.0, 0.0);
      vec3 sUpS = normalize(cross(sFwdS, sRightS));
      float spineLen = max(length(uChest - uRump) + 0.14 + wWind * 0.10, 0.1);
      float tBack = clamp(dot(uChest - p, sFwdS) / spineLen, 0.0, 1.35);
      float amp = tBack * tBack;
      float waveZ = sin(tBack * 5.2 - wWave) * (0.012 + wWind * 0.044) * amp;
      float waveY = (wSway * 0.085 + sin(tBack * 4.4 - wWave * 0.85 + 1.1) * (0.008 + wWind * 0.028)) * amp;
      vec3 cpW = p - sUpS * waveZ - sRightS * waveY;
      float rearLine = 0.08 + wWind * 0.11;
      float tCape = segParam(cpW, uRump - sFwdS * rearLine, uChest);
      float rearEdge = dot(cpW - (uRump - sFwdS * rearLine), sFwdS);
      float botEdge = dot(cpW - mix(uMid, uRump, 0.40), sUpS) + 0.012 - wLift * 0.55 * tBack;
      float folds = sin(dot(cpW - uMid, sRightS) * 26.0 + sin(tBack * 5.2 - wWave) * 1.8) * 0.06;
      vec3 red = mix(vec3(0.54, 0.08, 0.13), vec3(0.84, 0.17, 0.22), cel) + folds;
      vec3 gold = mix(vec3(0.76, 0.56, 0.16), vec3(0.99, 0.84, 0.36), cel);
      bool isTrim = (rearEdge < 0.024 && tCape < 0.35) || (botEdge < 0.020 && tCape < 0.82);
      return isTrim ? gold : red;
    }
    if (h.mat < 8.5) {
      // Varsity white crew socks with rolled cuff & two crisp crimson rings
      float dFL = sdLegSock(p, uLegFL[1], uLegFL[2], uLegRadii.x, 0.26, 0.008);
      float dFR = sdLegSock(p, uLegFR[1], uLegFR[2], uLegRadii.y, 0.26, 0.008);
      float dBL = sdLegSock(p, uLegBL[1], uLegBL[2], uLegRadii.z, 0.26, 0.008);
      float dBR = sdLegSock(p, uLegBR[1], uLegBR[2], uLegRadii.w, 0.26, 0.008);
      float tLeg = segParam(p, uLegFL[1], uLegFL[2]);
      float best = dFL;
      if (dFR < best) { best = dFR; tLeg = segParam(p, uLegFR[1], uLegFR[2]); }
      if (dBL < best) { best = dBL; tLeg = segParam(p, uLegBL[1], uLegBL[2]); }
      if (dBR < best) { best = dBR; tLeg = segParam(p, uLegBR[1], uLegBR[2]); }
      float sockT = clamp((tLeg - 0.26) / 0.74, 0.0, 1.0);
      vec3 whiteSock = mix(vec3(0.83, 0.81, 0.78), vec3(0.98, 0.97, 0.95), cel);
      vec3 redRing = mix(vec3(0.66, 0.15, 0.19), vec3(0.90, 0.26, 0.28), cel);
      if ((sockT > 0.18 && sockT < 0.30) || (sockT > 0.40 && sockT < 0.52)) return redRing;
      return whiteSock;
    }
    // Glossy honey-yellow rain boots with per-leg dark rubber sole
    float dBFL = sdLegBoot(p, uLegFL[1], uLegFL[2], uLegRadii.x);
    float dBFR = sdLegBoot(p, uLegFR[1], uLegFR[2], uLegRadii.y);
    float dBBL = sdLegBoot(p, uLegBL[1], uLegBL[2], uLegRadii.z);
    float dBBR = sdLegBoot(p, uLegBR[1], uLegBR[2], uLegRadii.w);
    float pawZ = uLegFL[2].z;
    float legR = uLegRadii.x;
    float bestB = dBFL;
    if (dBFR < bestB) { bestB = dBFR; pawZ = uLegFR[2].z; legR = uLegRadii.y; }
    if (dBBL < bestB) { bestB = dBBL; pawZ = uLegBL[2].z; legR = uLegRadii.z; }
    if (dBBR < bestB) { bestB = dBBR; pawZ = uLegBR[2].z; legR = uLegRadii.w; }
    if (p.z - pawZ < -legR * 0.35) return vec3(0.24, 0.16, 0.12);
    return mix(vec3(0.82, 0.56, 0.10), vec3(1.0, 0.81, 0.24), cel) + vec3(0.32) * spec;
  }
#endif

  // Base coat color
  vec3 col = uCoatBody;
  vec3 lightDir = normalize(vec3(0.35, 0.60, 0.78));
  float ndl = dot(n, lightDir);

  if (uIsDark < 0.5) {
    float cel = smoothstep(-0.05, 0.30, ndl);
    col = mix(uCoatShade, uCoatBody, cel);
  }

  // Coat markings
  if (uStyleFlag == 1 && uCurledBall == 0) {
    // Orange tabby: soft cream belly + crisp dorsal/forehead tabby stripes + white socks
    if (p.z < uMid.z - 0.04 && h.dBody < 0.04) col = mix(col, uCoatBelly, 0.85);
    float stripeWave = sin(p.x * 23.0 + p.z * 7.0);
    float topMask = smoothstep(-0.04, 0.16, p.z - uMid.z + 0.08);
    if (stripeWave > 0.50 && topMask > 0.2 && h.dBody < 0.03) col = uCoatStripes;
    if (h.dTail < 0.025 && sin(length(p - uTail[0]) * 36.0) > 0.30) col = uCoatStripes;
    if (hp.x > 0.04 && hp.z > 0.09 && abs(hp.y) < 0.13) {
      float fh = sin(hp.y * 52.0);
      if (fh > 0.36) col = uCoatStripes;
    }
    if (h.minLegZ < 0.078 && h.dLegs < 0.03) col = uCoatSocks;
  } else if (uStyleFlag == 2 && uCurledBall == 0) {
    // Tuxedo / cow cat: irregular white muzzle/cheek blaze (strictly below eyes), chest bib, flank patch & socks
    if (hp.x > 0.10 && (hp.z < -0.055 || (hp.y < -0.04 && hp.z < 0.02 && length(hp - vec3(0.14, -0.14, -0.05)) < 0.14))) {
      col = uCoatBelly;
    }
    if (hp.x < 0.2 && p.x > uChest.x + 0.04 && abs(p.y) < 0.115 && p.z < uChest.z + 0.08 && h.dBody < 0.04) {
      col = uCoatBelly;
    }
    if (length(p - (uMid + vec3(-0.04, -0.09, 0.06))) < 0.145 && h.dBody < 0.04) {
      col = uCoatBelly;
    }
    if (h.minLegZ < 0.085 && h.dLegs < 0.03) col = uCoatSocks;
  } else if (uStyleFlag == 3 && uCurledBall == 0) {
    // Calico: crisp asymmetric warm orange & deep charcoal patches
    vec3 orangePatch = vec3(0.90, 0.51, 0.20);
    vec3 darkPatch = vec3(0.11, 0.10, 0.12);
    if (length(hp - vec3(0.05, -0.15, 0.14)) < 0.21) col = orangePatch;
    if (length(hp - vec3(0.03,  0.17, 0.13)) < 0.18) col = darkPatch;
    if (length(p - (uRump + vec3(-0.02, 0.09, 0.09))) < 0.17) col = darkPatch;
    if (length(p - (uMid + vec3(0.02, -0.09, 0.10))) < 0.14) col = orangePatch;
    if (length(p - uTail[8]) < 0.12) col = orangePatch;
  }

  // Subtle crisp ink-line creases (classic Dotkin / Cat Cursor readability on matte black fur!)
  if (uCurledBall == 0) {
    float neckCrease = abs(h.dBody - h.dHead);
    float legCrease = abs(h.dBody - h.dLegs);
    float headLegCrease = abs(h.dHead - h.dLegs);
    float earCrease = abs(h.dHead - h.dEars);
    float graze = 1.0 - abs(dot(n, -rd));
    if (neckCrease < 0.011 && p.z > uChest.z - 0.02 && hp.x < 0.18 && uIsDark > 0.5) {
      col = mix(col, uCoatCrease, 0.72 * smoothstep(0.011, 0.002, neckCrease));
    }
    if (legCrease < 0.010 && h.dLegs < 0.03 && uIsDark > 0.5) {
      col = mix(col, uCoatCrease, 0.55 * smoothstep(0.010, 0.002, legCrease) * smoothstep(0.35, 0.75, graze));
    }
    if (uIsDark > 0.5) {
      if (headLegCrease < 0.015 && h.dLegs < 0.035) {
        col = mix(col, uCoatCrease, 0.85 * smoothstep(0.015, 0.002, headLegCrease));
      }
      if (h.dLegs < 0.014 && h.dHead > 0.003 && p.z > uChest.z - 0.02) {
        float liftEdge = smoothstep(0.42, 0.80, graze) * smoothstep(uChest.z - 0.02, uChest.z + 0.06, p.z);
        col = mix(col, uCoatCrease, liftEdge * 0.65);
      }
    } else if (headLegCrease < 0.013 && h.dLegs < 0.030) {
      col = mix(col, uCoatShade, 0.42 * smoothstep(0.013, 0.002, headLegCrease));
    }
    if (earCrease < 0.008 && uIsDark > 0.5) {
      col = mix(col, uCoatCrease, 0.35);
    }
  } else if (uIsDark > 0.5) {
    float ballTailCrease = abs(h.dBody - h.dTail);
    float ballEarCrease = abs(h.dBody - h.dEars);
    if (ballTailCrease < 0.011 || ballEarCrease < 0.009) {
      col = mix(col, uCoatCrease, 0.65);
    }
  }

  // Cute rosy 4-bean paw pad revealed cleanly on the raised palm ONLY during paw-lick (never smudged across cheek/eye!)
  if (uCurledBall == 0 && uLegFR[2].z > 0.30 && uLegFR[2].y < 0.21 && uHead.z - uLegFR[2].z > 0.12 && h.dLegs < 0.015) {
    float padLift = smoothstep(0.30, 0.34, uLegFR[2].z) * (1.0 - smoothstep(0.16, 0.21, uLegFR[2].y));
    vec3 rel = p - uLegFR[2];
    float dTip = length(rel);
    if (dTip > 1e-4 && dTip < uLegRadii.y * 1.18) {
      vec3 viewLocal = normalize(toLocal(-rd));
      vec3 palmDir = normalize(viewLocal * 0.72 + vec3(0.28, -0.22, -0.18));
      vec3 dirN = rel / dTip;
      float align = dot(dirN, palmDir);
      vec3 rawPR = cross(vec3(0.0, 0.0, 1.0), palmDir);
      vec3 padRight = length(rawPR) > 0.1 ? normalize(rawPR) : vec3(1.0, 0.0, 0.0);
      vec3 padUp = normalize(cross(palmDir, padRight));
      vec2 pu = vec2(dot(dirN, padRight), dot(dirN, padUp));
      float mainPad = 1.0 - smoothstep(0.22, 0.32, length((pu - vec2(0.0, -0.14)) / vec2(1.08, 0.80)));
      float t1 = 1.0 - smoothstep(0.11, 0.18, length(pu - vec2(-0.28, 0.20)));
      float t2 = 1.0 - smoothstep(0.11, 0.18, length(pu - vec2( 0.00, 0.28)));
      float t3 = 1.0 - smoothstep(0.11, 0.18, length(pu - vec2( 0.28, 0.20)));
      float beans = clamp(max(mainPad, max(t1, max(t2, t3))), 0.0, 1.0) * smoothstep(0.45, 0.72, align) * padLift;
      vec3 padCol = uIsDark > 0.5 ? vec3(0.96, 0.62, 0.72) : vec3(0.96, 0.64, 0.74);
      col = mix(col, padCol, beans * 0.90);
    }
  }

  // Subtle warm inner ear shading strictly on front-facing ears (zero side/back bleed)
  vec3 headN = uHeadInvRot * toLocal(n);
  if (h.dEars < 0.028 && hp.x > -0.02 && hp.z > 0.15 && abs(hp.y) > 0.115 && headN.x > 0.35) {
    float sidePress = hp.y > 0.0
      ? clamp((-uEarSwivel.y - 0.35) / 0.65, 0.0, 1.0)
      : clamp((-uEarSwivel.x - 0.35) / 0.65, 0.0, 1.0);
    vec2 earPos = vec2(
      abs(hp.y) - (0.172 + uEarFold * 0.048 + sidePress * 0.048),
      hp.z - (0.238 - uEarFold * 0.045 - sidePress * 0.055)
    );
    float tri = max(abs(earPos.x) * 2.15 + earPos.y * 0.92, -earPos.y * 1.15);
    float frontFade = smoothstep(0.35, 0.62, headN.x);
    if (tri < 0.068) {
      col = mix(col, uCoatEarInner, smoothstep(0.068, 0.048, tri) * 0.85 * frontFade);
    }
  }

  // Facial features strictly on the front hemisphere of the head (hp.x > 0.06), or peeking during roll ball.
  float eyeGate = uCurledBall == 1 ? -0.14 : 0.06;
  if (hp.x > eyeGate) {
    float sideY = abs(hp.y) - 0.106;
    float ez = hp.z - 0.005;
    vec2 ep = vec2(sideY, ez);

    if (uEyeMode == 0) {
      // Iconic bold ring eye (supports heterochromia, live gaze tracking & solid-coat eyelids)
      vec3 eyeCol = hp.y > 0.0 ? uCoatEyeR : uCoatEye;
      vec2 lookShift = vec2((hp.y > 0.0 ? -uEyeLook.x : uEyeLook.x) * 0.030, -uEyeLook.y * 0.025);
      float outerR = length(ep / vec2(0.070, 0.082));
      float gazeMag = clamp(length(uEyeLook), 0.0, 1.0);
      float pScale = clamp(uPupilScale, 0.50, 1.32) * (1.0 - gazeMag * 0.10);
      float innerR = length((ep - lookShift) / (vec2(0.042, 0.050) * pScale));
      float eyeMask = 1.0 - smoothstep(0.90, 1.04, outerR);
      float pupilMask = (1.0 - smoothstep(0.86, 1.05, innerR)) * eyeMask;
      col = mix(col, eyeCol, eyeMask);
      col = mix(col, uCoatPupil, pupilMask);
      float glint = length((ep - lookShift - vec2(-0.013, 0.017)) / vec2(0.013, 0.015));
      col = mix(col, vec3(1.0), (1.0 - smoothstep(0.7, 1.1, glint)) * eyeMask);

      // Clean solid coat upper eyelid (zero muddy noise at 96-160px)
      if (uUpperLid > 0.01 || abs(uBrowTilt) > 0.05) {
        float innerX = (abs(hp.y) - 0.106) / 0.068;
        float lidY = 0.082 - uUpperLid * 0.105 + innerX * uBrowTilt * 0.036;
        if (ez > lidY - 0.008 && eyeMask > 0.01) {
          float lidMask = smoothstep(lidY - 0.008, lidY + 0.005, ez);
          col = mix(col, uCoatBody, lidMask);
        }
      }
    } else if (uEyeMode == 1) {
      // Closed blink arc
      vec3 eyeCol = hp.y > 0.0 ? uCoatEyeR : uCoatEye;
      float arc = abs(ez + 0.012 - ep.x * ep.x * 1.2);
      if (abs(ep.x) < 0.055 && arc < 0.014) {
        col = mix(col, eyeCol, 1.0 - smoothstep(0.009, 0.014, arc));
      }
    } else if (uEyeMode == 2) {
      // Happy upward ^ ^ arc (Purr / Meow)
      float curve = ez - (0.022 - ep.x * ep.x * 10.5);
      float ad = abs(curve);
      if (abs(ep.x) < 0.056 && ad < 0.017) {
        col = mix(col, uCoatEye, 1.0 - smoothstep(0.011, 0.017, ad));
      }
    } else if (uEyeMode == 3) {
      // Peaceful downward u u arc (Sleep)
      float curve = ez - (-0.026 + ep.x * ep.x * 10.5);
      float ad = abs(curve);
      if (abs(ep.x) < 0.056 && ad < 0.016) {
        col = mix(col, uCoatEye, 1.0 - smoothstep(0.011, 0.016, ad));
      }
    } else if (uEyeMode == 4) {
      // Dizzy golden spiral (Fall)
      float r = length(ep);
      if (r < 0.072) {
        float ang = atan(ep.y, ep.x) * sign(hp.y);
        float sp = abs(fract(r * 24.0 - ang / 6.28318 + uPhase * 2.0) - 0.5);
        float mask = (1.0 - smoothstep(0.18, 0.28, sp)) * (1.0 - smoothstep(0.062, 0.072, r));
        col = mix(col, uCoatEye, mask);
      }
    } else if (uEyeMode == 5) {
      // Sparkling 4-point golden star eyes (Drool / Excited for dried fish!)
      float pulse = 1.0 + 0.08 * sin(uPhase * 6.28318 * 2.0);
      vec2 sp = ep / pulse;
      float ax = abs(sp.x);
      float ay = abs(sp.y);
      float starD = min(ax * 1.48 + ay * 0.44, ay * 1.48 + ax * 0.44);
      float outerStar = 1.0 - smoothstep(0.064, 0.076, starD);
      float innerStar = 1.0 - smoothstep(0.050, 0.062, starD);
      float coreDot = 1.0 - smoothstep(0.015, 0.028, length(sp));
      if (uIsDark < 0.5) {
        // Warm amber outline keeps star eyes crisp on snow-white / calico coats
        col = mix(col, vec3(0.76, 0.40, 0.06), outerStar);
      }
      col = mix(col, vec3(1.0, 0.84, 0.18), innerStar);
      col = mix(col, vec3(1.0, 0.99, 0.88), coreDot);
    }

    // Open Meow mouth with cute tiny white fangs!
    if (uMouthOpen > 0.5 && hp.x > 0.13) {
      vec2 mp = vec2(hp.y, hp.z + 0.095);
      float mDist = length(mp / vec2(0.048, 0.056));
      if (mDist < 1.0) {
        col = mix(col, uCoatMouth, 1.0 - smoothstep(0.86, 1.0, mDist));
        // Tongue highlight
        if (mp.y < -0.012 && length(mp - vec2(0.0, -0.025)) < 0.032) {
          col = mix(col, vec3(0.98, 0.62, 0.68), 0.7);
        }
        // Two crisp tiny white fangs along upper lip
        float fL = max(abs(mp.x + 0.022) * 1.4 + (0.038 - mp.y) * 0.45, mp.y - 0.038);
        float fR = max(abs(mp.x - 0.022) * 1.4 + (0.038 - mp.y) * 0.45, mp.y - 0.038);
        if (mp.y > 0.010 && (fL < 0.014 || fR < 0.014)) {
          col = vec3(1.0);
        }
      }
    } else if (uMouthMode == 2 && hp.x > 0.15) {
      // Clean tiny surprised/confused 'o' mouth (used only by explicit expressions)
      float od = length(vec2(hp.y, hp.z + 0.088) / vec2(0.022, 0.028));
      if (od < 1.0) {
        col = mix(col, uCoatMouth, 1.0 - smoothstep(0.76, 1.0, od));
      }
    } else if (uMouthMode == 3 && hp.x > 0.13) {
      // Cute animated coral-pink licking tongue with smooth upward feline lick stroke
      float cyc = uPhase * 6.28318 * 6.0;
      float lickOut = 0.5 + 0.5 * sin(cyc);
      float lickX = sin(cyc * 0.5) * 0.015 + 0.010;
      float lickY = -0.094 + lickOut * 0.016;
      vec2 mp = vec2(hp.y - lickX, hp.z - lickY);
      float smileD = abs(hp.z + 0.072 - (hp.y * hp.y) * 5.0);
      if (abs(hp.y) < 0.044 && smileD < 0.011) {
        col = mix(col, uCoatMouth, 1.0 - smoothstep(0.006, 0.011, smileD));
      }
      float tScale = 0.80 + 0.26 * lickOut;
      float tDist = length(mp / (vec2(0.032, 0.044) * tScale));
      if (tDist < 1.0) {
        vec3 tCol = mix(vec3(0.95, 0.44, 0.55), vec3(1.0, 0.72, 0.78), smoothstep(0.014, -0.028, mp.y));
        float groove = exp(-mp.x * mp.x * 16000.0) * smoothstep(-0.024, 0.018, mp.y);
        tCol = mix(tCol, vec3(0.78, 0.26, 0.38), groove * 0.45);
        col = mix(col, tCol, 1.0 - smoothstep(0.80, 1.0, tDist));
      }
    }

    // Soft cozy rosy blush (only for happy / cuddly expressions)
    if (uBlush > 0.01 && hp.x > 0.11) {
      float bl = length(vec2(abs(hp.y) - 0.165, hp.z + 0.055) / vec2(0.040, 0.024));
      if (bl < 1.0) {
        col = mix(col, vec3(0.95, 0.50, 0.58), (1.0 - smoothstep(0.25, 1.0, bl)) * uBlush);
      }
    }

    // Tiny subtle nose for non-black coats & tuxedo cow cat
    if ((uIsDark < 0.5 || uStyleFlag == 2) && uMouthOpen < 0.5 && hp.x > 0.17) {
      float nd = length(vec2(hp.y, hp.z + 0.058) / vec2(0.024, 0.016));
      if (nd < 1.0) col = mix(col, uCoatNose, 1.0 - smoothstep(0.75, 1.0, nd));
    }

    // Forehead animated loading spinner!
    if (uShowSpinner > 0.5 && hp.x > 0.10) {
      vec2 sp = vec2(hp.y, hp.z - 0.115);
      for (int i = 0; i < 8; i++) {
        float a = float(i) / 8.0 * 6.28318;
        vec2 dp = vec2(cos(a), sin(a)) * 0.048;
        float dd = length(sp - dp);
        float bright = fract(float(i) / 8.0 - uPhase + 1.0);
        if (dd < 0.0135) {
          float al = (1.0 - smoothstep(0.0085, 0.0135, dd)) * (0.28 + 0.72 * bright);
          col = mix(col, vec3(1.0), al);
        }
      }
    }
  }

  return col;
}

void main() {
  vec2 uv = (gl_FragCoord.xy / uRes) * 2.0 - 1.0;
  vec3 rd = normalize(vec3(0.0, -COS_E, -SIN_E));
  vec3 camRight = vec3(1.0, 0.0, 0.0);
  vec3 camUp = vec3(0.0, -SIN_E, COS_E);
  vec3 ro = CAM_TARGET + uv.x * CAM_SPAN * camRight + uv.y * CAM_SPAN * camUp - rd * 3.0;

  float t = 0.0;
  float minDist = 10.0;
  float minT = 0.0;
  bool hit = false;
  Hit h;
  h.d = 10.0; h.mat = 0.0; h.dBody = 10.0; h.dHead = 10.0;
  h.dLegs = 10.0; h.dEars = 10.0; h.dTail = 10.0; h.minLegZ = 1.0;
  Hit minH = h;

  // Bounding sphere early-out around the cat skips all empty corner rays cleanly.
  vec3 bsCenter = vec3(0.0, 0.0, 0.38);
  vec3 oc = ro - bsCenter;
  float b = dot(oc, rd);
  float c = dot(oc, oc) - 0.98 * 0.98;
  float disc = b * b - c;

  if (disc >= 0.0) {
    float sdisc = sqrt(disc);
    t = max(0.0, -b - sdisc);
    float tMax = -b + sdisc;
    for (int i = min(uZero, 0); i < 40; i++) {
      vec3 wp = ro + rd * t;
      h = mapScene(wp);
      if (h.d < minDist) {
        minDist = h.d;
        minT = t;
        minH = h;
      }
      if (h.d < 0.0016) {
        hit = true;
        break;
      }
      t += h.d * 0.90;
      if (t > tMax) break;
    }
  }

  float px = (2.0 * CAM_SPAN) / max(uRes.x, 1.0);
  float aaBand = px * 1.15;

  if (hit || minDist < 0.0016 + aaBand) {
    float evalT = hit ? t : minT;
    Hit evalH = h;
    if (!hit) {
      evalH = minH;
    }
    vec3 wp = ro + rd * evalT;
    vec3 n = calcNormal(wp);
    vec3 col = shadeCat(wp, n, rd, evalH);
    float catCov = hit ? 1.0 : (1.0 - smoothstep(0.0016, 0.0016 + aaBand, minDist));
    fragColor = vec4(mix(vec3(1.0), col, catCov), 1.0);
    return;
  }

  // Premultiplied Porter-Duff over compositing:
  // 1) dynamic ground shadow, 2) subtle clean outer halo, 3) crisp pure white sticker border
  vec3 outCol = vec3(0.0);
  float outA = 0.0;

  if (uPeekMode == 0 && rd.z < -0.01) {
    float tz = -ro.z / rd.z;
    if (tz > 0.0) {
      vec3 gp = ro + rd * tz;
      vec2 sp = vec2(gp.x + 0.06, gp.y - 0.02);
      float hScale = clamp(1.0 - (uMid.z - 0.28) * 1.15, 0.68, 1.12);
      float sd = length(sp / (uShadowInfo * hScale));
      float shA = (1.0 - smoothstep(0.32, 1.15, sd)) * (0.22 * clamp(hScale, 0.72, 1.05));
      outCol = vec3(0.06, 0.05, 0.08) * shA;
      outA = shA;
    }
  }

  float borderW = 0.041;
  if (uGlowRim > 0.5) {
    float glowA = (1.0 - smoothstep(borderW, borderW + px * 8.5, minDist)) * 0.52;
    if (glowA > 0.001) {
      vec3 glowCol = mix(uCoatEye, vec3(1.0), 0.25);
      vec3 glowPre = glowCol * glowA;
      outCol = glowPre + outCol * (1.0 - glowA);
      outA = glowA + outA * (1.0 - glowA);
    }
  } else {
    float haloA = (1.0 - smoothstep(borderW, borderW + px * 2.4, minDist)) * 0.16;
    if (haloA > 0.001) {
      vec3 haloPre = vec3(0.10, 0.09, 0.12) * haloA;
      outCol = haloPre + outCol * (1.0 - haloA);
      outA = haloA + outA * (1.0 - haloA);
    }
  }

  float whiteA = 1.0 - smoothstep(borderW - px * 0.85, borderW + px * 0.85, minDist);
  if (whiteA > 0.001) {
    vec3 whitePre = vec3(1.0) * whiteA;
    outCol = whitePre + outCol * (1.0 - whiteA);
    outA = whiteA + outA * (1.0 - whiteA);
  }

  fragColor = vec4(outCol, outA);
}`;

function clamp(v, lo, hi) {
  return Math.max(lo, Math.min(hi, v));
}

function rotMatYawPitchRoll(yaw, pitch, roll) {
  // Returns inverse rotation matrix (transpose of R_z(yaw) * R_y(-pitch) * R_x(roll)) in column-major order for GLSL.
  const cy = Math.cos(yaw);
  const sy = Math.sin(yaw);
  const cp = Math.cos(pitch);
  const sp = Math.sin(pitch);
  const cr = Math.cos(roll);
  const sr = Math.sin(roll);
  // R_pr = R_pitch * R_roll:
  const p00 = cp;
  const p01 = -sp * sr;
  const p02 = -sp * cr;
  const p10 = 0;
  const p11 = cr;
  const p12 = -sr;
  const p20 = sp;
  const p21 = cp * sr;
  const p22 = cp * cr;
  // R = R_z(yaw) * R_pr:
  const r00 = cy * p00 - sy * p10;
  const r01 = cy * p01 - sy * p11;
  const r02 = cy * p02 - sy * p12;
  const r10 = sy * p00 + cy * p10;
  const r11 = sy * p01 + cy * p11;
  const r12 = sy * p02 + cy * p12;
  const r20 = p20;
  const r21 = p21;
  const r22 = p22;
  // Transpose (inverse) in column-major layout for WebGL uniformMatrix3fv:
  return new Float32Array([r00, r01, r02, r10, r11, r12, r20, r21, r22]);
}

// 4-beat grounded feline leg helper (stance 68% at constant ground Z, swing 32% smooth lift arc).
function fourBeatLeg(phase, offset, bx, sy, hipZ, reach, liftH, isBack) {
  const cyc = ((phase + offset) % 1 + 1) % 1;
  const stanceFrac = 0.68;
  let xOff = 0;
  let lift = 0;
  if (cyc < stanceFrac) {
    // Linear backward push along the ground = zero paw skating!
    const u = cyc / stanceFrac;
    xOff = reach * (1 - 2 * u);
    lift = 0;
  } else {
    // Smooth swing forward with crisp rounded lift
    const u = (cyc - stanceFrac) / (1 - stanceFrac);
    const s = 0.5 - 0.5 * Math.cos(u * Math.PI);
    xOff = reach * (-1 + 2 * s);
    lift = Math.sin(u * Math.PI) * liftH;
  }
  const midX = bx + xOff * 0.52 + (isBack ? -0.028 : 0.022);
  return [
    [bx, sy * 0.92, hipZ],
    [midX, sy, 0.155 + lift * 0.68],
    [bx + xOff, sy, 0.055 + lift],
  ];
}

// Rotary feline gallop leg helper (short ~32% push-off, ~68% airborne reach & tuck).
function gallopLeg(phase, offset, hipPt, reachFwd, reachBack, liftH, isBack) {
  const cyc = ((phase + offset) % 1 + 1) % 1;
  const stanceFrac = 0.32;
  const bx = hipPt[0];
  const sy = hipPt[1];
  const hipZ = hipPt[2];
  const bodyLift = Math.max(0, hipZ - 0.285);
  let xOff = 0;
  let pawZ = 0.055 + bodyLift * 0.82;
  if (cyc < stanceFrac) {
    const u = cyc / stanceFrac;
    xOff = reachFwd - (reachFwd + reachBack) * u;
  } else {
    const u = (cyc - stanceFrac) / (1 - stanceFrac);
    const s = 0.5 - 0.5 * Math.cos(u * Math.PI);
    xOff = -reachBack + (reachFwd + reachBack) * s;
    pawZ = 0.055 + Math.sin(u * Math.PI) * liftH + bodyLift * 0.62;
  }
  const midX = bx + xOff * 0.44 + (isBack ? 0.030 : -0.024);
  const midZ = (hipZ + pawZ) * 0.5 + (isBack ? 0.015 : -0.008);
  return [
    [bx, sy * 0.90, hipZ],
    [midX, sy * 1.02, midZ],
    [bx + xOff, sy, pawZ],
  ];
}

function drawRoundRect(c, x, y, w, h, r) {
  const rad = Math.min(r, w / 2, h / 2);
  c.beginPath();
  c.moveTo(x + rad, y);
  c.arcTo(x + w, y, x + w, y + h, rad);
  c.arcTo(x + w, y + h, x, y + h, rad);
  c.arcTo(x, y + h, x, y, rad);
  c.arcTo(x, y, x + w, y, rad);
  c.closePath();
}

function sampleCatmullRom(pts, outCount = 9) {
  const n = pts.length;
  const out = [];
  for (let i = 0; i < outCount; i++) {
    const f = (i / (outCount - 1)) * (n - 1);
    const idx = Math.min(n - 2, Math.floor(f));
    const t = f - idx;
    const t2 = t * t;
    const t3 = t2 * t;
    const p0 = pts[Math.max(0, idx - 1)];
    const p1 = pts[idx];
    const p2 = pts[idx + 1];
    const p3 = pts[Math.min(n - 1, idx + 2)];
    out.push([
      0.5 * (2 * p1[0] + (-p0[0] + p2[0]) * t + (2 * p0[0] - 5 * p1[0] + 4 * p2[0] - p3[0]) * t2 + (-p0[0] + 3 * p1[0] - 3 * p2[0] + p3[0]) * t3),
      0.5 * (2 * p1[1] + (-p0[1] + p2[1]) * t + (2 * p0[1] - 5 * p1[1] + 4 * p2[1] - p3[1]) * t2 + (-p0[1] + 3 * p1[1] - 3 * p2[1] + p3[1]) * t3),
      0.5 * (2 * p1[2] + (-p0[2] + p2[2]) * t + (2 * p0[2] - 5 * p1[2] + 4 * p2[2] - p3[2]) * t2 + (-p0[2] + 3 * p1[2] - 3 * p2[2] + p3[2]) * t3),
    ]);
  }
  return out;
}

function drawHeart(c, x, y, size, color) {
  c.save();
  c.translate(x, y);
  c.fillStyle = color;
  c.beginPath();
  c.moveTo(0, size * 0.36);
  c.bezierCurveTo(-size * 0.72, -size * 0.12, -size * 0.65, -size * 0.75, 0, -size * 0.25);
  c.bezierCurveTo(size * 0.65, -size * 0.75, size * 0.72, -size * 0.12, 0, size * 0.36);
  c.closePath();
  c.lineWidth = 5;
  c.strokeStyle = '#ffffff';
  c.stroke();
  c.fill();
  c.restore();
}

function buildFragSrc(withOutfits) {
  return `#version 300 es\n${withOutfits ? '#define USE_OUTFITS 1\n' : ''}${FRAG_SRC}`;
}

function compileShader(gl, type, src) {
  const sh = gl.createShader(type);
  gl.shaderSource(sh, src);
  gl.compileShader(sh);
  if (!gl.getShaderParameter(sh, gl.COMPILE_STATUS)) {
    const info = gl.getShaderInfoLog(sh);
    gl.deleteShader(sh);
    throw new Error(`Shader compile failed: ${info}`);
  }
  return sh;
}

export class SdfCat {
  constructor(canvas) {
    this.canvas = canvas;
    this.ctx = canvas.getContext('2d');
    this.w = canvas.width;
    this.h = canvas.height;
    this.currentPose = null;
    this.lastTime = 0;
    this.lastDt = 0.016;
    this.cloth = {
      wind: 0.14,
      sway: 0.0,
      swayVel: 0.0,
      lift: 0.0,
      liftVel: 0.0,
      wavePhase: 0.0,
      prevHeading: null,
    };
    this.gaze = {
      eyeX: 0, eyeY: 0,
      targetEyeX: 0, targetEyeY: 0,
      yaw: 0, yawVel: 0, targetYaw: 0,
      pitch: 0, pitchVel: 0, targetPitch: 0,
      roll: 0, rollVel: 0, targetRoll: 0,
      leanX: 0, leanY: 0,
      earLag: 0,
      energy: 0,
      active: false,
    };

    this.glCanvas = document.createElement('canvas');
    this.glCanvas.width = this.w;
    this.glCanvas.height = this.h;
    this.gl = this.glCanvas.getContext('webgl2', {
      alpha: true,
      premultipliedAlpha: true,
      antialias: false,
      preserveDrawingBuffer: false,
    });
    this.ready = false;
    if (!this.gl) {
      console.error('WebGL2 unavailable for SdfCat');
      return;
    }

    try {
      const gl = this.gl;
      this.vs = compileShader(gl, gl.VERTEX_SHADER, VERT_SRC);
      this.quadBuf = gl.createBuffer();
      gl.bindBuffer(gl.ARRAY_BUFFER, this.quadBuf);
      gl.bufferData(
        gl.ARRAY_BUFFER,
        new Float32Array([-1, -1, 3, -1, -1, 3]),
        gl.STATIC_DRAW,
      );
      this.progBase = this.compileProgram(false);
      this.progOutfits = null;
      this.ready = true;
    } catch (err) {
      console.error('SdfCat init failed:', err);
    }
  }

  compileProgram(withOutfits) {
    const gl = this.gl;
    const fs = compileShader(gl, gl.FRAGMENT_SHADER, buildFragSrc(withOutfits));
    const prog = gl.createProgram();
    gl.attachShader(prog, this.vs);
    gl.attachShader(prog, fs);
    gl.linkProgram(prog);
    if (!gl.getProgramParameter(prog, gl.LINK_STATUS)) {
      throw new Error(`Program link failed: ${gl.getProgramInfoLog(prog)}`);
    }
    gl.useProgram(prog);
    gl.bindBuffer(gl.ARRAY_BUFFER, this.quadBuf);
    const loc = gl.getAttribLocation(prog, 'aPos');
    gl.enableVertexAttribArray(loc);
    gl.vertexAttribPointer(loc, 2, gl.FLOAT, false, 0, 0);

    const u = (name) => gl.getUniformLocation(prog, name);
    return {
      prog,
      u: {
        res: u('uRes'),
        zero: u('uZero'),
        heading: u('uHeading'),
        phase: u('uPhase'),
        eyeMode: u('uEyeMode'),
        mouthOpen: u('uMouthOpen'),
        mouthMode: u('uMouthMode'),
        upperLid: u('uUpperLid'),
        browTilt: u('uBrowTilt'),
        pupilScale: u('uPupilScale'),
        blush: u('uBlush'),
        earSwivel: u('uEarSwivel'),
        showSpinner: u('uShowSpinner'),
        curledBall: u('uCurledBall'),
        ballSpin: u('uBallSpin'),
        peekMode: u('uPeekMode'),
        hat: u('uHat'),
        glasses: u('uGlasses'),
        neck: u('uNeck'),
        clothes: u('uClothes'),
        socks: u('uSocks'),
        clothDyn: u('uClothDyn'),
        rump: u('uRump'),
        mid: u('uMid'),
        chest: u('uChest'),
        radii: u('uRadii'),
        head: u('uHead'),
        headRadii: u('uHeadRadii'),
        earScale: u('uEarScale'),
        tailScale: u('uTailScale'),
        headInvRot: u('uHeadInvRot'),
        earFold: u('uEarFold'),
        legFL: [u('uLegFL[0]'), u('uLegFL[1]'), u('uLegFL[2]')],
        legFR: [u('uLegFR[0]'), u('uLegFR[1]'), u('uLegFR[2]')],
        legBL: [u('uLegBL[0]'), u('uLegBL[1]'), u('uLegBL[2]')],
        legBR: [u('uLegBR[0]'), u('uLegBR[1]'), u('uLegBR[2]')],
        legRadii: u('uLegRadii'),
        tail: Array.from({ length: 9 }, (_, i) => u(`uTail[${i}]`)),
        shadowInfo: u('uShadowInfo'),
        coatBody: u('uCoatBody'),
        coatShade: u('uCoatShade'),
        coatCrease: u('uCoatCrease'),
        coatEarInner: u('uCoatEarInner'),
        coatEye: u('uCoatEye'),
        coatEyeR: u('uCoatEyeR'),
        eyeLook: u('uEyeLook'),
        glowRim: u('uGlowRim'),
        coatPupil: u('uCoatPupil'),
        coatNose: u('uCoatNose'),
        coatMouth: u('uCoatMouth'),
        coatBelly: u('uCoatBelly'),
        coatSocks: u('uCoatSocks'),
        coatStripes: u('uCoatStripes'),
        isDark: u('uIsDark'),
        styleFlag: u('uStyleFlag'),
      },
    };
  }

  syncSize() {
    const cw = Math.max(1, this.canvas.width | 0);
    const ch = Math.max(1, this.canvas.height | 0);
    if (cw !== this.w || ch !== this.h) {
      this.w = cw;
      this.h = ch;
      this.glCanvas.width = cw;
      this.glCanvas.height = ch;
    }
  }

  projectToScreen(localPt, heading) {
    const ch = Math.cos(heading);
    const sh = Math.sin(heading);
    const wx = localPt[0] * ch - localPt[1] * sh;
    const wy = localPt[0] * sh + localPt[1] * ch;
    const wz = localPt[2];
    const dx = wx - CAM_TARGET[0];
    const dy = wy - CAM_TARGET[1];
    const dz = wz - CAM_TARGET[2];
    const u = dx / CAM_SPAN;
    const v = (-dy * SIN_E + dz * COS_E) / CAM_SPAN;
    return {
      x: (u * 0.5 + 0.5) * this.w,
      y: (0.5 - v * 0.5) * this.h,
    };
  }

  buildPose(state, gaze = null) {
    const action = state.action || 'idle';
    const coat = COATS[state.coat] || COATS.black;
    const phase = Number.isFinite(state.phase) ? clamp(state.phase, 0, 0.9999) : 0;
    const p = phase * Math.PI * 2;
    const rollDir = state.rollDir < 0 ? -1 : 1;
    const eyeLookX = gaze ? gaze.eyeX : (Number.isFinite(state.eyeLookX) ? clamp(state.eyeLookX, -1, 1) : 0);
    const eyeLookY = gaze ? gaze.eyeY : (Number.isFinite(state.eyeLookY) ? clamp(state.eyeLookY, -1, 1) : 0);
    const gazeMag = Math.min(1, Math.hypot(eyeLookX, eyeLookY));

    // Default neutral standing pose (meters-ish toy scale, z = 0 ground).
    let rump = [-0.21, 0.0, 0.29];
    let mid = [0.0, 0.0, 0.30];
    let chest = [0.18, 0.0, 0.32];
    let radii = [0.16, 0.155, 0.155];
    let head = [0.24, 0.0, 0.53];
    let headYaw = Number.isFinite(state.headYaw) ? clamp(state.headYaw, -0.62, 0.62) : 0.0;
    let headPitch = 0.0;
    let headRoll = 0.0;
    let earFold = 0.0;
    let earSwivel = [0.0, 0.0];
    let eyeMode = 0;
    let upperLid = 0.0;
    let browTilt = 0.0;
    let pupilScale = 1.0;
    let blush = 0.0;
    let mouthMode = 0;
    let mouthOpen = 0.0;
    let showSpinner = 0.0;
    let curledBall = 0;
    let ballSpin = 0.0;
    let peekMode = 0;
    let shadowInfo = [0.56, 0.38];

    const legs = {
      fl: [[0.16, -0.095, 0.29], [0.17, -0.10, 0.155], [0.17, -0.10, 0.055]],
      fr: [[0.16,  0.095, 0.29], [0.17,  0.10, 0.155], [0.17,  0.10, 0.055]],
      bl: [[-0.17, -0.105, 0.28], [-0.19, -0.11, 0.15], [-0.17, -0.105, 0.055]],
      br: [[-0.17,  0.105, 0.28], [-0.19,  0.11, 0.15], [-0.17,  0.105, 0.055]],
    };
    const legRadii = [0.058, 0.058, 0.062, 0.062];

    // Default tail: graceful question-mark curve to +Y side for organic front/3-4 silhouettes.
    let tail = [
      [-0.29, 0.02, 0.31],
      [-0.41, 0.11, 0.37],
      [-0.45, 0.22, 0.49],
      [-0.40, 0.29, 0.63],
      [-0.30, 0.30, 0.72],
    ];

    if (action === 'idle') {
      const br = Math.sin(p) * 0.015;
      mid[2] += br * 0.7;
      chest[2] += br;
      head[2] += br * 1.1;
      tail[1][1] += Math.sin(p - 0.5) * 0.022;
      tail[2][1] += Math.sin(p - 1.0) * 0.045;
      tail[3][1] += Math.sin(p - 1.6) * 0.072;
      tail[4][1] += Math.sin(p - 2.1) * 0.092;
      tail[4][2] += Math.cos(p - 1.8) * 0.018;
      headPitch += -eyeLookY * 0.12;
      if (phase > 0.76 && phase < 0.84) eyeMode = 1;
    } else if (action === 'walk') {
      // True 4-beat feline lateral sequence: BL(0.00) -> FL(0.25) -> BR(0.50) -> FR(0.75)
      const shBob = Math.sin((phase + 0.25) * 4.0 * Math.PI) * 0.018;
      const hpBob = Math.sin(phase * 4.0 * Math.PI) * 0.020;
      const sway = Math.sin(p) * 0.018;
      rump[1] += -sway * 0.65;
      rump[2] += hpBob;
      mid[1] += sway * 0.45;
      mid[2] += (shBob + hpBob) * 0.5;
      chest[1] += sway * 0.65;
      chest[2] += shBob;
      head[1] += sway * 0.35;
      head[2] += shBob * 0.8 + Math.sin(p * 2.0) * 0.008;
      headRoll = Math.sin(p) * 0.045;

      legs.bl = fourBeatLeg(phase, 0.00, -0.17, -0.105, 0.28 + hpBob * 0.7, 0.145, 0.105, true);
      legs.fl = fourBeatLeg(phase, 0.25,  0.16, -0.100, 0.29 + shBob * 0.7, 0.150, 0.110, false);
      legs.br = fourBeatLeg(phase, 0.50, -0.17,  0.105, 0.28 + hpBob * 0.7, 0.145, 0.105, true);
      legs.fr = fourBeatLeg(phase, 0.75,  0.16,  0.100, 0.29 + shBob * 0.7, 0.150, 0.110, false);

      tail = [
        [-0.29, -sway * 0.8, 0.31 + hpBob],
        [-0.42, Math.sin(p - 0.5) * 0.045, 0.36 + hpBob * 0.6],
        [-0.53, Math.sin(p - 1.1) * 0.080, 0.48 + hpBob * 0.35],
        [-0.55, Math.sin(p - 1.7) * 0.110, 0.62 + Math.sin(p - 1.0) * 0.02],
        [-0.45, Math.sin(p - 2.3) * 0.130, 0.72 + Math.sin(p - 1.5) * 0.025],
      ];
    } else if (action === 'run') {
      // Rotary feline gallop/bound: stretch & airborne flight -> front catch -> gathered coil -> hind launch
      const flex = Math.sin(p); // +1 stretched airborne, -1 gathered coiled
      const flight = Math.pow(Math.max(0, Math.sin(p - 0.15)), 1.3) * 0.135;
      const airborne = flight / 0.135;
      const rock = Math.cos(p) * 0.042; // +chest up on launch, -chest down on catch
      rump[0] = -0.21 - flex * 0.050;
      rump[2] = 0.27 + flight - rock - flex * 0.015;
      chest[0] = 0.185 + flex * 0.055;
      chest[2] = 0.31 + flight + rock + flex * 0.015;
      mid[0] = (rump[0] + chest[0]) * 0.5;
      mid[2] = (rump[2] + chest[2]) * 0.5 + Math.max(0, -flex) * 0.055;
      head = [chest[0] + 0.085, 0.0, chest[2] + 0.195 - Math.max(0, flex) * 0.015];
      headPitch = -0.14 - flex * 0.045;
      earFold = 0.32;
      pupilScale = 1.12;
      shadowInfo = [0.68 - airborne * 0.18 + Math.max(0, flex) * 0.05, 0.36 - airborne * 0.09];

      legs.bl = gallopLeg(phase, 0.00, [rump[0] + 0.04, -0.105, rump[2] - 0.01], 0.20, 0.26, 0.155, true);
      legs.br = gallopLeg(phase, 0.10, [rump[0] + 0.04,  0.105, rump[2] - 0.01], 0.20, 0.26, 0.155, true);
      legs.fl = gallopLeg(phase, 0.62, [chest[0] - 0.01, -0.100, chest[2] - 0.02], 0.25, 0.18, 0.145, false);
      legs.fr = gallopLeg(phase, 0.72, [chest[0] - 0.01,  0.100, chest[2] - 0.02], 0.25, 0.18, 0.145, false);

      tail = [
        [rump[0] - 0.07, 0.00, rump[2] + 0.02],
        [rump[0] - 0.19, Math.sin(p - 0.5) * 0.032, rump[2] + 0.04 + rock * 0.4],
        [rump[0] - 0.31, Math.sin(p - 1.1) * 0.060, rump[2] + 0.07 + Math.sin(p - 1.1) * 0.035],
        [rump[0] - 0.41, Math.sin(p - 1.7) * 0.086, rump[2] + 0.11 + Math.sin(p - 1.7) * 0.045],
        [rump[0] - 0.48, Math.sin(p - 2.3) * 0.106, rump[2] + 0.14 + Math.sin(p - 2.3) * 0.052],
      ];
    } else if (action === 'sit' || action === 'load') {
      const isInteractiveStandby = action === 'sit' && state.activeToy && state.activeToy !== 'none' && !state.toyMenuOpen;
      const br = Math.sin(p) * 0.012;
      rump = [-0.13, 0.0, 0.18];
      mid = [-0.02, 0.0, 0.27 + br * 0.5];
      chest = [0.10, 0.0, 0.38 + br * 0.8];
      radii = [0.19, 0.17, 0.155];
      head = [0.13, 0.0, 0.57 + br];
      legs.fl = [[0.10, -0.09, 0.33], [0.16, -0.095, 0.18], [0.18, -0.085, 0.055]];
      legs.fr = [[0.10,  0.09, 0.33], [0.16,  0.095, 0.18], [0.18,  0.085, 0.055]];
      legs.bl = [[-0.14, -0.12, 0.16], [-0.08, -0.15, 0.10], [0.02, -0.14, 0.055]];
      legs.br = [[-0.14,  0.12, 0.16], [-0.08,  0.15, 0.10], [0.02,  0.14, 0.055]];
      if (isInteractiveStandby) {
        const g = gaze || { leanX: eyeLookX, leanY: eyeLookY, yaw: clamp(-eyeLookX * 0.56, -0.56, 0.56), pitch: 0.02 - eyeLookY * 0.22, roll: eyeLookX * 0.10, earLag: 0, energy: 0 };
        mid[1] += -g.leanX * 0.010;
        chest[0] += Math.max(0, g.leanY) * 0.010;
        chest[1] += -g.leanX * 0.022;
        head[0] += Math.max(0, g.leanY) * 0.022;
        head[1] += -g.leanX * 0.046;
        head[2] += -g.leanY * 0.026;
        headYaw = g.yaw;
        headPitch = g.pitch;
        headRoll = g.roll;
        earSwivel = [g.leanX * 0.15 + g.earLag, -g.leanX * 0.11 - g.earLag];
        pupilScale = 1.12 + g.energy * 0.10;
        const swish = Math.sin(p * 2.0) * (0.045 + g.energy * 0.04);
        tail = [
          [-0.22, 0.06, 0.12],
          [-0.28, 0.21, 0.08],
          [-0.18, 0.30, 0.06],
          [-0.02, 0.29 + swish * 0.7, 0.058],
          [0.12, 0.23 + swish, 0.06],
        ];
        if (phase > 0.84 && phase < 0.885) eyeMode = 1;
      } else {
        tail = [
          [-0.22, 0.06, 0.12],
          [-0.28, 0.21, 0.08],
          [-0.18, 0.30, 0.06],
          [-0.02, 0.29 + Math.sin(p - 0.8) * 0.032, 0.058],
          [0.12, 0.23 + Math.sin(p - 1.5) * 0.052, 0.06],
        ];
        if (action === 'sit') {
          headPitch += -eyeLookY * 0.12;
          if (phase > 0.76 && phase < 0.85) eyeMode = 1;
        }
      }
      if (action === 'load') showSpinner = 1.0;
    } else if (action === 'left' || action === 'right' || action === 'both') {
      // 4-stage paw swat: wind-up (0-.20) -> fast strike (.20-.44) -> impact hold (.44-.62) -> retract (.62-1.0)
      let ext = 0;
      let wind = 0;
      if (phase < 0.20) {
        const u = phase / 0.20;
        wind = Math.sin(u * Math.PI * 0.5);
        ext = -0.18 * wind;
      } else if (phase < 0.44) {
        const u = (phase - 0.20) / 0.24;
        ext = -0.18 + 1.18 * (1 - Math.pow(1 - u, 2));
      } else if (phase < 0.62) {
        ext = 1.0;
      } else {
        const u = (phase - 0.62) / 0.38;
        ext = 1.0 - (0.5 - 0.5 * Math.cos(u * Math.PI));
      }
      const fwd = Math.max(0, ext);
      rump = [-0.21 - wind * 0.03, 0.0, 0.26 - wind * 0.02];
      mid = [-0.02 - wind * 0.02, 0.0, 0.30 + fwd * 0.035];
      chest = [0.16 - wind * 0.03, 0.0, 0.35 + fwd * 0.045 - wind * 0.02];
      head = [0.21 - wind * 0.02, 0.0, 0.56 + fwd * 0.03];
      headRoll = (action === 'left' ? -1 : action === 'right' ? 1 : 0) * (fwd * 0.13 - wind * 0.05);
      pupilScale = 1.15;

      const reach = (leg, sideY, spread) => {
        const targetY = action === 'both' ? sideY + spread : sideY * 0.28;
        const cockZ = wind * 0.16;
        leg[0] = [0.15 - wind * 0.03, sideY * 0.9, 0.34 + fwd * 0.03];
        leg[1] = [0.26 + ext * 0.12, sideY * 0.72 + targetY * 0.28, 0.24 + fwd * 0.03 + cockZ];
        leg[2] = [0.32 + ext * 0.22, targetY, 0.10 + fwd * 0.04 + cockZ * 1.15];
      };
      if (action === 'left' || action === 'both') reach(legs.fl, -0.10, action === 'both' ? -0.05 : -0.01);
      if (action === 'right' || action === 'both') reach(legs.fr, 0.10, action === 'both' ? 0.05 : 0.01);
      legs.bl = [[-0.20, -0.11, 0.25], [-0.22, -0.12, 0.14], [-0.20, -0.11, 0.055]];
      legs.br = [[-0.20,  0.11, 0.25], [-0.22,  0.12, 0.14], [-0.20,  0.11, 0.055]];
      tail = [
        [-0.29, 0.03, 0.29],
        [-0.43, 0.11, 0.37],
        [-0.51, 0.19, 0.50],
        [-0.47, 0.24, 0.64],
        [-0.36, 0.26, 0.73],
      ];
    } else if (action === 'stretch') {
      const amp = state.fixed ? 1.0 : clamp((Number.isFinite(state.gait) ? state.gait : 1.0) * 1.4, 0.0, 1.0);
      const bounce = Math.abs(Math.sin(p * 2.0)) * 0.025 * amp;
      rump = [-0.22, 0.0, 0.35 + bounce];
      mid = [-0.02, 0.0, 0.24 + bounce * 0.5];
      chest = [0.19, 0.0, 0.17];
      head = [0.33, 0.0, 0.36 + bounce * 0.25];
      headPitch = 0.18;
      headRoll = Math.sin(p) * 0.05 * amp;
      shadowInfo = [0.68, 0.36];
      legs.fl = [[0.19, -0.09, 0.18], [0.35, -0.092, 0.09], [0.50, -0.085, 0.055]];
      legs.fr = [[0.19,  0.09, 0.18], [0.35,  0.092, 0.09], [0.50,  0.085, 0.055]];
      legs.bl = fourBeatLeg(phase, 0.0, -0.22, -0.11, 0.34 + bounce * 0.6, 0.15 * amp, 0.115 * amp, true);
      legs.br = fourBeatLeg(phase, 0.5, -0.22,  0.11, 0.34 + bounce * 0.6, 0.15 * amp, 0.115 * amp, true);
      tail = [
        [-0.29, 0.02, 0.38 + bounce],
        [-0.39, 0.11 + Math.sin(p - 0.5) * 0.04 * amp, 0.50 + bounce * 0.8],
        [-0.41, 0.20 + Math.sin(p - 1.1) * 0.075 * amp, 0.63 + bounce * 0.4],
        [-0.34, 0.25 + Math.sin(p - 1.7) * 0.105 * amp, 0.73 + Math.sin(p - 1.0) * 0.02 * amp],
        [-0.23, 0.27 + Math.sin(p - 2.3) * 0.12 * amp, 0.79 + Math.sin(p - 1.5) * 0.025 * amp],
      ];
    } else if (action === 'roll') {
      curledBall = 1;
      ballSpin = p * rollDir;
      const bounce = Math.abs(Math.sin(p * 2.0)) * 0.032;
      head = [0.0, 0.0, 0.30 + bounce];
      mid[2] = 0.30 + bounce;
      shadowInfo = [0.46 - bounce * 1.2, 0.34];
    } else if (action === 'meow') {
      const pop = Math.sin(Math.min(1, phase * 1.4) * Math.PI);
      rump = [-0.14, 0.0, 0.20];
      mid = [-0.01, 0.0, 0.29 + pop * 0.02];
      chest = [0.12, 0.0, 0.39 + pop * 0.04];
      radii = [0.185, 0.165, 0.155];
      head = [0.15, 0.0, 0.59 + pop * 0.04];
      headPitch = 0.28;
      eyeMode = 2;
      mouthOpen = 1.0;
      mouthMode = 1;
      legs.fl = [[0.12, -0.09, 0.34], [0.17, -0.095, 0.19], [0.18, -0.085, 0.055]];
      legs.fr = [[0.12,  0.09, 0.34], [0.17,  0.095, 0.19], [0.18,  0.085, 0.055]];
      legs.bl = [[-0.14, -0.115, 0.18], [-0.09, -0.135, 0.11], [-0.01, -0.125, 0.055]];
      legs.br = [[-0.14,  0.115, 0.18], [-0.09,  0.135, 0.11], [-0.01,  0.125, 0.055]];
      tail = [
        [-0.24, 0.06, 0.21],
        [-0.35, 0.18, 0.33],
        [-0.37, 0.28, 0.50],
        [-0.30, 0.33, 0.65],
        [-0.19, 0.34, 0.74],
      ];
    } else if (action === 'purr') {
      // Rhythmic happy sway + alternating front-paw kneading ("踩奶")
      const sway = Math.sin(p * 2.0);
      const kneadL = Math.max(0, Math.sin(p * 4.0)) * 0.065;
      const kneadR = Math.max(0, -Math.sin(p * 4.0)) * 0.065;
      rump = [-0.12, sway * 0.018, 0.19];
      mid = [0.0, sway * 0.028, 0.28];
      chest = [0.11, sway * 0.036, 0.37];
      radii = [0.185, 0.165, 0.155];
      head = [0.14, sway * 0.042, 0.56];
      headRoll = sway * 0.14;
      eyeMode = 2;
      blush = 0.30;
      legs.fl = [[0.11, -0.09, 0.32], [0.16, -0.09, 0.18 + kneadL * 0.5], [0.17, -0.085, 0.055 + kneadL]];
      legs.fr = [[0.11,  0.09, 0.32], [0.16,  0.09, 0.18 + kneadR * 0.5], [0.17,  0.085, 0.055 + kneadR]];
      legs.bl = [[-0.13, -0.115, 0.18], [-0.07, -0.135, 0.11], [0.0, -0.125, 0.055]];
      legs.br = [[-0.13,  0.115, 0.18], [-0.07,  0.135, 0.11], [0.0,  0.125, 0.055]];
      tail = [
        [-0.23, 0.11, 0.21],
        [-0.34, 0.24 + Math.sin(p * 2.0 - 0.5) * 0.04, 0.31],
        [-0.35, 0.34 + Math.sin(p * 2.0 - 1.1) * 0.075, 0.45],
        [-0.28, 0.38 + Math.sin(p * 2.0 - 1.7) * 0.105, 0.58],
        [-0.18, 0.38 + Math.sin(p * 2.0 - 2.3) * 0.12, 0.66],
      ];
    } else if (action === 'fall') {
      // Comic 3-part fall: tip wobble (0-.20) -> bouncy impact w/ flailing paws (.20-.78) -> dazed settle (.78-1)
      let bounceZ = 0;
      let tilt = 0;
      if (phase < 0.20) {
        const u = phase / 0.20;
        bounceZ = Math.sin(u * Math.PI) * 0.08;
        tilt = u * 0.25;
      } else if (phase < 0.36) {
        const u = (phase - 0.20) / 0.16;
        bounceZ = Math.sin(u * Math.PI) * 0.055;
      }
      const wig = Math.sin(p * 3.5);
      const wig2 = Math.cos(p * 4.2);
      rump = [-0.18, 0.0, 0.16 + bounceZ];
      mid = [0.0, 0.0, 0.15 + bounceZ * 0.8];
      chest = [0.17, 0.0, 0.16 + bounceZ];
      radii = [0.16, 0.165, 0.155];
      head = [0.31, 0.05, 0.20 + bounceZ * 1.1];
      headRoll = 0.22 + wig * 0.09 + tilt;
      earFold = 0.38;
      eyeMode = 4;
      shadowInfo = [0.76, 0.40];
      legs.fl = [[0.15, -0.11, 0.18 + bounceZ], [0.21, -0.14 + wig * 0.02, 0.31], [0.24, -0.13 + wig * 0.05, 0.43]];
      legs.fr = [[0.15,  0.11, 0.18 + bounceZ], [0.12,  0.14 - wig2 * 0.02, 0.32], [0.09,  0.13 - wig2 * 0.05, 0.44]];
      legs.bl = [[-0.16, -0.11, 0.18 + bounceZ], [-0.22, -0.14 - wig2 * 0.02, 0.31], [-0.24, -0.13 - wig2 * 0.05, 0.42]];
      legs.br = [[-0.16,  0.11, 0.18 + bounceZ], [-0.12,  0.14 + wig * 0.02, 0.32], [-0.09,  0.13 + wig * 0.05, 0.43]];
      tail = [
        [-0.29, 0.01, 0.12 + bounceZ],
        [-0.43, 0.10 + wig * 0.03, 0.08],
        [-0.56, 0.15 + wig * 0.04, 0.075],
        [-0.67, 0.11, 0.085],
        [-0.73, 0.04, 0.10],
      ];
    } else if (action === 'lie') {
      // Relaxed sphinx loaf with organic eye-led spring head turn & subtle shoulder lean
      const br = Math.sin(p) * 0.014;
      const g = gaze || { leanX: eyeLookX, leanY: eyeLookY, yaw: clamp(-eyeLookX * 0.56, -0.56, 0.56), pitch: -0.04 - eyeLookY * 0.24, roll: eyeLookX * 0.11, earLag: 0, energy: 0 };
      const twitch = Math.pow(Math.max(0, Math.sin(p * 2.0)), 4.0) * 0.035 + Math.sin(p * 3.0) * 0.045 * g.energy;
      rump = [-0.16, 0.0, 0.15 + br * 0.4];
      mid = [0.0, -g.leanX * 0.010, 0.17 + br * 0.6];
      chest = [0.15 + Math.max(0, g.leanY) * 0.012, -g.leanX * 0.026, 0.18 + br * 0.5 - g.leanY * 0.010];
      radii = [0.18, 0.17, 0.16];
      head = [0.22 + Math.max(0, g.leanY) * 0.028, -g.leanX * 0.052, 0.36 + br * 0.6 - g.leanY * 0.032];
      headYaw = g.yaw;
      headPitch = g.pitch;
      headRoll = g.roll;
      earFold = 0.10 * (1 - gazeMag * 0.75);
      earSwivel = [g.leanX * 0.15 + g.earLag, -g.leanX * 0.11 - g.earLag];
      pupilScale = 1.0 + g.energy * 0.14;
      upperLid = 0.14 * (1 - gazeMag);
      if (phase > 0.82 && phase < 0.87) eyeMode = 1;
      shadowInfo = [0.64, 0.40];
      legs.fl = [[0.14, -0.09, 0.15], [0.22, -0.095, 0.09], [0.29, -0.075, 0.055]];
      legs.fr = [[0.14,  0.09, 0.15], [0.22,  0.095, 0.09], [0.29,  0.075, 0.055]];
      legs.bl = [[-0.16, -0.12, 0.13], [-0.11, -0.16, 0.085], [-0.02, -0.15, 0.055]];
      legs.br = [[-0.16,  0.12, 0.13], [-0.11,  0.16, 0.085], [-0.02,  0.15, 0.055]];
      tail = [
        [-0.27, 0.02, 0.11],
        [-0.36, 0.16, 0.078],
        [-0.28, 0.28, 0.060],
        [-0.10, 0.31 + twitch * 0.6, 0.058],
        [0.08, 0.28 + twitch, 0.060],
      ];
    } else if (action === 'sleep') {
      const br = Math.sin(p) * 0.020;
      const earTwitch = Math.pow(Math.max(0, Math.sin(p * 3.0)), 14.0) * 0.22;
      rump = [-0.14, -0.07, 0.14 + br * 0.4];
      mid = [0.0, -0.01, 0.15 + br * 0.7];
      chest = [0.13, 0.05, 0.14 + br * 0.4];
      radii = [0.185, 0.18, 0.16];
      head = [0.18, 0.14, 0.21 + br * 0.35];
      headPitch = -0.12;
      headRoll = 0.22;
      earFold = 0.18;
      earSwivel = [earTwitch, 0.0];
      eyeMode = 3;
      shadowInfo = [0.64, 0.44];
      legs.fl = [[0.11, 0.0, 0.12], [0.18, -0.03, 0.07], [0.25, 0.04, 0.055]];
      legs.fr = [[0.11, 0.09, 0.12], [0.16, 0.16, 0.07], [0.22, 0.16, 0.055]];
      legs.bl = [[-0.14, -0.11, 0.12], [-0.11, -0.16, 0.08], [-0.03, -0.16, 0.055]];
      legs.br = [[-0.14, 0.0, 0.11], [-0.09, -0.02, 0.07], [-0.01, -0.02, 0.055]];
      tail = [
        [-0.24, -0.04, 0.10],
        [-0.31, 0.13, 0.075],
        [-0.22, 0.27, 0.06],
        [-0.05, 0.32, 0.056],
        [0.13, 0.28, 0.056],
      ];
    } else if (action === 'wake') {
      const arch = Math.sin(phase * Math.PI);
      rump = [-0.19, 0.0, 0.25 + arch * 0.08];
      mid = [0.0, 0.0, 0.28 + arch * 0.14];
      chest = [0.18, 0.0, 0.27 - arch * 0.05];
      head = [0.29, 0.0, 0.45 + arch * 0.02];
      headPitch = 0.26 * arch;
      mouthOpen = arch > 0.35 ? 1.0 : 0.0;
      eyeMode = 2;
      legs.fl[2] = [0.26 + arch * 0.09, -0.10, 0.06];
      legs.fr[2] = [0.26 + arch * 0.09,  0.10, 0.06];
      tail = [
        [-0.29, 0.04, 0.28 + arch * 0.08],
        [-0.38, 0.15, 0.41 + arch * 0.08],
        [-0.39, 0.25, 0.56 + arch * 0.08],
        [-0.31, 0.30, 0.68 + arch * 0.08],
        [-0.20, 0.32, 0.75 + arch * 0.08],
      ];
    } else if (action === 'feed' || action === 'groom') {
      const easeCos = (t) => 0.5 - 0.5 * Math.cos(clamp(t, 0, 1) * Math.PI);
      const lerp3 = (a, b, t) => [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t];
      const lerpLeg = (a, b, t) => [lerp3(a[0], b[0], t), lerp3(a[1], b[1], t), lerp3(a[2], b[2], t)];
      const bez3 = (a, b, cPt, t) => {
        const mt = 1 - t;
        return [
          mt * mt * a[0] + 2 * mt * t * b[0] + t * t * cPt[0],
          mt * mt * a[1] + 2 * mt * t * b[1] + t * t * cPt[1],
          mt * mt * a[2] + 2 * mt * t * b[2] + t * t * cPt[2],
        ];
      };
      const bezLeg = (a, b, cPt, t) => [bez3(a[0], b[0], cPt[0], t), bez3(a[1], b[1], cPt[1], t), bez3(a[2], b[2], cPt[2], t)];

      const computeGroom = (u, fromEatingBow) => {
        const FR_REST = [[0.10, 0.095, 0.34], [0.16, 0.100, 0.18], [0.18, 0.085, 0.055]];
        const FR_LICK = [[0.12, 0.120, 0.34], [0.23, 0.225, 0.29], [0.37, 0.105, 0.35]];
        const FR_OVER_EAR = [[0.12, 0.125, 0.35], [0.13, 0.335, 0.47], [0.15, 0.295, 0.71]];
        const FR_MID_CHEEK = [[0.12, 0.125, 0.35], [0.21, 0.335, 0.38], [0.28, 0.315, 0.50]];
        const FR_LOW_CHEEK = [[0.12, 0.120, 0.34], [0.25, 0.275, 0.30], [0.37, 0.145, 0.36]];
        const FL_SIT = [[0.10, -0.095, 0.34], [0.16, -0.100, 0.18], [0.18, -0.085, 0.055]];
        const FL_BOW = [[0.14, -0.095, 0.23], [0.26, -0.105, 0.14], [0.31, -0.085, 0.055]];
        const FR_BOW = [[0.14,  0.095, 0.23], [0.20,  0.105, 0.14], [0.22,  0.085, 0.055]];
        const FR_HALF = lerpLeg(FR_REST, FR_LICK, 0.52);

        const faceWashStroke = (wu, depthScale) => {
          rump = [-0.13, 0.0, 0.19];
          mid = [0.0, 0.0, 0.27];
          chest = [0.10, 0.0, 0.38];
          head = [0.14, 0.0, 0.56];
          eyeMode = 2;
          mouthMode = 0;
          blush = 0.48;
          legs.fl = FL_SIT;
          if (wu < 0.28) {
            const t = easeCos(wu / 0.28);
            const yBump = 0.065 * Math.sin(t * Math.PI);
            const leg = lerpLeg(FR_LICK, FR_OVER_EAR, t);
            leg[1][1] += yBump * 0.7;
            leg[2][1] += yBump;
            legs.fr = leg;
            const earPress = Math.sin(clamp((wu - 0.18) / 0.42, 0, 1) * Math.PI);
            earSwivel = [0.06, -0.35 - 0.55 * earPress];
            headYaw = 0.24;
            headPitch = -0.12 + 0.04 * t;
            headRoll = -0.13 - 0.03 * t;
          } else if (wu < 0.82) {
            const s = easeCos((wu - 0.28) / 0.54);
            const lean = Math.sin(s * Math.PI) * depthScale;
            legs.fr = bezLeg(FR_OVER_EAR, FR_MID_CHEEK, FR_LOW_CHEEK, s);
            const earPress = Math.sin(clamp((wu - 0.20) / 0.42, 0, 1) * Math.PI);
            earSwivel = [0.06, -0.35 - 0.55 * earPress];
            chest[1] = -0.014 * lean;
            head[1] = -0.022 * lean;
            head[2] = 0.56 - 0.018 * lean;
            headYaw = 0.24 - 0.12 * s;
            headPitch = -0.08 - 0.11 * lean;
            headRoll = -0.16 - 0.14 * lean;
          } else {
            const t = easeCos((wu - 0.82) / 0.18);
            legs.fr = lerpLeg(FR_LOW_CHEEK, FR_LICK, t);
            earSwivel = [0.06 - 0.01 * t, -0.35 * (1 - t) + 0.05 * t];
            headYaw = 0.12 + 0.12 * t;
            headPitch = -0.08 - 0.04 * t;
            headRoll = -0.16 + 0.03 * t;
          }
        };

        legs.bl = [[-0.14, -0.115, 0.18], [-0.09, -0.135, 0.11], [-0.01, -0.125, 0.055]];
        legs.br = [[-0.14,  0.115, 0.18], [-0.09,  0.135, 0.11], [-0.01,  0.125, 0.055]];

        if (u < 0.10) {
          // 1) Snappy sit-up & content lip-lick, starting smooth paw lift at u=0.04..0.10
          const t = easeCos(u / 0.10);
          const liftT = easeCos((u - 0.04) / 0.06);
          if (fromEatingBow) {
            rump = [-0.13, 0.0, 0.19];
            mid = [0.0, 0.0, 0.23 + 0.04 * t];
            chest = [0.17 - 0.07 * t, 0.0, 0.23 + 0.15 * t];
            head = [0.30 - 0.16 * t, 0.0, 0.27 + 0.29 * t];
            headYaw = 0.24 * t;
            headPitch = -0.22 + 0.10 * t;
            headRoll = -0.13 * t;
            legs.fl = lerpLeg(FL_BOW, FL_SIT, t);
            const baseR = lerpLeg(FR_BOW, FR_REST, t);
            legs.fr = lerpLeg(baseR, FR_LICK, 0.52 * liftT);
          } else {
            rump = [-0.13, 0.0, 0.19];
            mid = [0.0, 0.0, 0.27];
            chest = [0.10, 0.0, 0.38];
            head = [0.14, 0.0, 0.56];
            headYaw = 0.24 * t;
            headPitch = -0.12 * t;
            headRoll = -0.13 * t;
            legs.fl = FL_SIT;
            legs.fr = lerpLeg(FR_REST, FR_HALF, liftT);
          }
          earSwivel = [0.05 * t, 0.05 * t];
          eyeMode = 2;
          mouthMode = 3;
          blush = 0.42;
        } else if (u < 0.38) {
          // 2) Delicate Paw-Lick #1 (2 unhurried coupled head + paw licks, paw clearly below eyes!)
          const lu = (u - 0.10) / 0.28;
          const finishLift = easeCos(lu / 0.16);
          const stroke = lu < 0.16 ? 0 : (((lu - 0.16) / 0.84) * 2.0) % 1.0;
          const dip = Math.sin(stroke * Math.PI);
          rump = [-0.13, 0.0, 0.19];
          mid = [0.0, 0.0, 0.27];
          chest = [0.10, 0.0, 0.38];
          head = [0.14, 0.0, 0.56 - 0.022 * dip];
          headYaw = 0.24;
          headPitch = -0.12 - 0.10 * dip;
          headRoll = -0.13 - 0.05 * dip;
          earSwivel = [0.05, 0.05];
          eyeMode = 2;
          mouthMode = 3;
          blush = 0.44;
          legs.fl = FL_SIT;
          const lickPaw = [
            FR_LICK[0],
            [FR_LICK[1][0], FR_LICK[1][1], FR_LICK[1][2] + 0.012 * dip],
            [FR_LICK[2][0] - 0.012 * dip, FR_LICK[2][1], FR_LICK[2][2] + 0.020 * dip],
          ];
          legs.fr = lu < 0.16 ? lerpLeg(FR_HALF, FR_LICK, finishLift) : lickPaw;
        } else if (u < 0.60) {
          // 3) Big Circular Ear-to-Cheek Face Wash #1 (asymmetric right-ear squish!)
          faceWashStroke((u - 0.38) / 0.22, 1.0);
        } else if (u < 0.72) {
          // 4) Quick Mid-Wash Paw Re-Lick (1 crisp coupled lick)
          const ru = (u - 0.60) / 0.12;
          const dip = Math.sin(ru * Math.PI);
          rump = [-0.13, 0.0, 0.19];
          mid = [0.0, 0.0, 0.27];
          chest = [0.10, 0.0, 0.38];
          head = [0.14, 0.0, 0.56 - 0.020 * dip];
          headYaw = 0.24;
          headPitch = -0.12 - 0.09 * dip;
          headRoll = -0.13 - 0.04 * dip;
          earSwivel = [0.05, 0.05];
          eyeMode = 2;
          mouthMode = 3;
          blush = 0.46;
          legs.fl = FL_SIT;
          legs.fr = [
            FR_LICK[0],
            [FR_LICK[1][0], FR_LICK[1][1], FR_LICK[1][2] + 0.012 * dip],
            [FR_LICK[2][0] - 0.012 * dip, FR_LICK[2][1], FR_LICK[2][2] + 0.018 * dip],
          ];
        } else if (u < 0.90) {
          // 5) Big Circular Ear-to-Cheek Face Wash #2
          faceWashStroke((u - 0.72) / 0.18, 1.12);
        } else {
          // 6) Content Paw Lower & Proud Settle
          const su = (u - 0.90) / 0.10;
          const s = easeCos(su);
          const sway = Math.sin(su * Math.PI) * 0.06;
          rump = [-0.13, 0.0, 0.19];
          mid = [0.0, sway * 0.15, 0.27];
          chest = [0.10, sway * 0.25, 0.38];
          head = [0.14, sway * 0.30, 0.56];
          headYaw = 0.24 * (1 - s);
          headPitch = -0.12 * (1 - s) + 0.04 * s;
          headRoll = -0.13 * (1 - s) + sway;
          earSwivel = [0.05 * (1 - s), 0.05 * (1 - s)];
          eyeMode = 2;
          mouthMode = 0;
          blush = 0.44;
          legs.fl = FL_SIT;
          legs.fr = lerpLeg(FR_LICK, FR_REST, s);
        }

        const tw = Math.sin(p * 2.5) * 0.032;
        tail = [
          [-0.22, 0.06, 0.13],
          [-0.30, 0.22, 0.09],
          [-0.24, 0.33, 0.065],
          [-0.08, 0.36 + tw * 0.6, 0.062],
          [0.08, 0.33 + tw, 0.064],
        ];
      };

      radii = [0.185, 0.165, 0.155];
      if (action === 'groom') {
        computeGroom(phase, false);
      } else if (phase < 0.10) {
        const u = phase / 0.10;
        const s = easeCos(u);
        rump = [-0.14, 0.0, 0.20];
        mid = [0.0, 0.0, 0.27 - s * 0.04];
        chest = [0.13 + s * 0.04, 0.0, 0.34 - s * 0.11];
        head = [0.20 + s * 0.10, 0.0, 0.48 - s * 0.21];
        headPitch = -0.28 * s;
        pupilScale = 1.22;
        blush = 0.16 * s;
        legs.bl = [[-0.14, -0.115, 0.18], [-0.09, -0.135, 0.11], [-0.01, -0.125, 0.055]];
        legs.br = [[-0.14,  0.115, 0.18], [-0.09,  0.135, 0.11], [-0.01,  0.125, 0.055]];
        legs.fl = [[0.14, -0.095, 0.26 - s * 0.03], [0.22 + s * 0.04, -0.105, 0.14], [0.24 + s * 0.07, -0.085, 0.055]];
        legs.fr = [[0.14,  0.095, 0.26 - s * 0.03], [0.20,  0.105, 0.14], [0.22,  0.085, 0.055]];
        tail = [
          [-0.23, 0.06, 0.19],
          [-0.35, 0.18 + Math.sin(p * 3) * 0.05, 0.32],
          [-0.36, 0.28 + Math.sin(p * 3 - 0.8) * 0.08, 0.49],
          [-0.29, 0.32 + Math.sin(p * 3 - 1.5) * 0.11, 0.64],
          [-0.19, 0.33 + Math.sin(p * 3 - 2.0) * 0.12, 0.72],
        ];
      } else if (phase < 0.44) {
        const bu = (((phase - 0.10) / 0.34) * 4.0) % 1.0;
        const isBite = bu < 0.38;
        const biteAmt = isBite ? Math.sin((bu / 0.38) * Math.PI) : 0.0;
        const chewAmt = !isBite ? Math.sin(((bu - 0.38) / 0.62) * Math.PI) : 0.0;
        rump = [-0.14, 0.0, 0.20];
        mid = [0.0, 0.0, 0.23 + chewAmt * 0.01];
        chest = [0.17, 0.0, 0.23 + chewAmt * 0.015];
        head = [0.30, 0.0, 0.27 - biteAmt * 0.03 + chewAmt * 0.02];
        headPitch = isBite ? (-0.28 - biteAmt * 0.06) : (-0.22 + chewAmt * 0.03);
        headRoll = !isBite ? Math.sin(((phase - 0.10) / 0.34) * Math.PI * 8.0) * 0.07 : 0.0;
        earFold = 0.16 * biteAmt;
        eyeMode = isBite ? 0 : 2;
        mouthOpen = biteAmt > 0.25 ? 1.0 : 0.0;
        mouthMode = isBite ? 1 : 0;
        blush = 0.36;
        legs.bl = [[-0.14, -0.115, 0.18], [-0.09, -0.135, 0.11], [-0.01, -0.125, 0.055]];
        legs.br = [[-0.14,  0.115, 0.18], [-0.09,  0.135, 0.11], [-0.01,  0.125, 0.055]];
        legs.fl = [[0.14, -0.095, 0.23], [0.26, -0.105, 0.14], [0.31, -0.085, 0.055]];
        legs.fr = [[0.14,  0.095, 0.23], [0.20,  0.105, 0.14], [0.22,  0.085, 0.055]];
        tail = [
          [-0.23, 0.06, 0.19],
          [-0.35, 0.18 + Math.sin(p * 3) * 0.05, 0.32],
          [-0.36, 0.28 + Math.sin(p * 3 - 0.8) * 0.08, 0.49],
          [-0.29, 0.32 + Math.sin(p * 3 - 1.5) * 0.11, 0.64],
          [-0.19, 0.33 + Math.sin(p * 3 - 2.0) * 0.12, 0.72],
        ];
      } else {
        computeGroom((phase - 0.44) / 0.56, true);
      }
    } else if (action === 'peek') {
      const g = gaze || { leanX: eyeLookX, leanY: eyeLookY, yaw: clamp(-eyeLookX * 0.56, -0.56, 0.56), pitch: 0.02 - eyeLookY * 0.24, roll: eyeLookX * 0.11, earLag: 0, energy: 0 };
      peekMode = 1;
      rump = [-0.15, 0.0, -0.02];
      mid = [-0.10, 0.0, 0.02];
      chest = [-0.04, -g.leanX * 0.022, 0.06];
      radii = [0.135, 0.145, 0.155];
      head = [0.04 + Math.max(0, g.leanY) * 0.024, -g.leanX * 0.050, 0.23 + Math.sin(p) * 0.006 - g.leanY * 0.028];
      headYaw = g.yaw;
      headPitch = g.pitch;
      headRoll = g.roll;
      earSwivel = [g.leanX * 0.15 + g.earLag, -g.leanX * 0.11 - g.earLag];
      pupilScale = 1.10 + g.energy * 0.12;
      if (phase > 0.83 && phase < 0.875) eyeMode = 1;
      legs.fl = [[0.02, -0.14 - g.leanX * 0.012, 0.04], [0.13, -0.16, 0.045], [0.22, -0.155, 0.038]];
      legs.fr = [[0.02,  0.14 - g.leanX * 0.012, 0.04], [0.13,  0.16, 0.045], [0.22,  0.155, 0.038]];
      legRadii[0] = 0.058;
      legRadii[1] = 0.058;
      legRadii[2] = 0.001;
      legRadii[3] = 0.001;
    } else if (action === 'pounce') {
      // 4-stage cat pounce: crouch wiggle (0-.24) -> stretched leap (.24-.64) -> slam (.64-.84) -> recover (.84-1)
      if (phase < 0.24) {
        const u = phase / 0.24;
        const wig = Math.sin(u * Math.PI * 5.0) * 0.032;
        rump = [-0.21, wig, 0.27];
        mid = [-0.02, wig * 0.35, 0.21];
        chest = [0.17, 0.0, 0.16];
        radii = [0.165, 0.16, 0.155];
        head = [0.27, 0.0, 0.34];
        headPitch = -0.10;
        earFold = 0.30;
        pupilScale = 1.24;
        shadowInfo = [0.68, 0.36];
        legs.fl = [[0.16, -0.095, 0.16], [0.24, -0.105, 0.09], [0.27, -0.095, 0.055]];
        legs.fr = [[0.16,  0.095, 0.16], [0.24,  0.105, 0.09], [0.27,  0.095, 0.055]];
        legs.bl = [[-0.20, -0.11 + wig * 0.5, 0.24], [-0.24, -0.125, 0.12], [-0.21, -0.115, 0.055]];
        legs.br = [[-0.20,  0.11 + wig * 0.5, 0.24], [-0.24,  0.125, 0.12], [-0.21,  0.115, 0.055]];
        tail = [
          [-0.31, wig * 1.1, 0.26],
          [-0.45, -wig * 0.6, 0.22],
          [-0.56, wig * 0.5, 0.26],
          [-0.63, -wig * 0.8, 0.36],
          [-0.66, wig * 0.4, 0.46],
        ];
      } else if (phase < 0.64) {
        const u = (phase - 0.24) / 0.40;
        const arc = Math.sin(u * Math.PI);
        rump = [-0.26, 0.0, 0.28 + arc * 0.14];
        mid = [0.0, 0.0, 0.30 + arc * 0.16];
        chest = [0.24, 0.0, 0.26 + arc * 0.12];
        radii = [0.15, 0.145, 0.155];
        head = [0.35, 0.0, 0.46 + arc * 0.10];
        headPitch = -0.06;
        earFold = 0.22;
        pupilScale = 1.28;
        shadowInfo = [0.64 - arc * 0.18, 0.32 - arc * 0.08];
        legs.fl = [[0.23, -0.09, 0.25 + arc * 0.11], [0.38, -0.095, 0.18 + arc * 0.08], [0.52, -0.085, 0.12 + arc * 0.06]];
        legs.fr = [[0.23,  0.09, 0.25 + arc * 0.11], [0.38,  0.095, 0.18 + arc * 0.08], [0.52,  0.085, 0.12 + arc * 0.06]];
        legs.bl = [[-0.25, -0.10, 0.27 + arc * 0.13], [-0.40, -0.105, 0.20 + arc * 0.11], [-0.52, -0.10, 0.15 + arc * 0.10]];
        legs.br = [[-0.25,  0.10, 0.27 + arc * 0.13], [-0.40,  0.105, 0.20 + arc * 0.11], [-0.52,  0.10, 0.15 + arc * 0.10]];
        tail = [
          [-0.36, 0.0, 0.30 + arc * 0.12],
          [-0.50, 0.02, 0.34 + arc * 0.10],
          [-0.62, 0.05, 0.39 + arc * 0.06],
          [-0.72, 0.07, 0.45 + arc * 0.03],
          [-0.78, 0.08, 0.50],
        ];
      } else if (phase < 0.84) {
        rump = [-0.21, 0.0, 0.26];
        mid = [0.0, 0.0, 0.21];
        chest = [0.19, 0.0, 0.18];
        radii = [0.168, 0.162, 0.158];
        head = [0.30, 0.0, 0.36];
        headPitch = -0.18;
        earFold = 0.18;
        pupilScale = 1.22;
        shadowInfo = [0.72, 0.38];
        legs.fl = [[0.18, -0.095, 0.18], [0.34, -0.105, 0.095], [0.46, -0.095, 0.055]];
        legs.fr = [[0.18,  0.095, 0.18], [0.34,  0.105, 0.095], [0.46,  0.095, 0.055]];
        legs.bl = [[-0.20, -0.11, 0.24], [-0.24, -0.12, 0.13], [-0.20, -0.11, 0.055]];
        legs.br = [[-0.20,  0.11, 0.24], [-0.24,  0.12, 0.13], [-0.20,  0.11, 0.055]];
        tail = [
          [-0.30, 0.0, 0.27],
          [-0.42, 0.08, 0.36],
          [-0.46, 0.16, 0.49],
          [-0.40, 0.22, 0.62],
          [-0.30, 0.24, 0.70],
        ];
      } else {
        const u = (phase - 0.84) / 0.16;
        rump = [-0.21, 0.0, 0.26 + u * 0.03];
        mid = [0.0, 0.0, 0.21 + u * 0.09];
        chest = [0.19, 0.0, 0.18 + u * 0.14];
        head = [0.30 - u * 0.06, 0.0, 0.36 + u * 0.17];
        headPitch = -0.18 * (1 - u);
        legs.fl = [[0.18, -0.095, 0.18 + u * 0.11], [0.34 - u * 0.17, -0.10, 0.095 + u * 0.06], [0.46 - u * 0.29, -0.095, 0.055]];
        legs.fr = [[0.18,  0.095, 0.18 + u * 0.11], [0.34 - u * 0.17,  0.10, 0.095 + u * 0.06], [0.46 - u * 0.29,  0.095, 0.055]];
      }
    } else if (action === 'sniff') {
      // Calm curious nose-low sniffing (zero high-frequency twitching!)
      const sweep = Math.sin(p);
      const sniffBob = Math.sin(p * 2.0) * 0.008;
      const walking = state.fixed ? (Number.isFinite(state.gait) ? state.gait > 0.1 : true) : (Number.isFinite(state.gait) && state.gait > 0.05);
      rump = [-0.20, -sweep * 0.010, 0.30 + (walking ? Math.abs(Math.sin(p * 2.0)) * 0.012 : 0)];
      mid = [0.0, 0.0, 0.24 + sniffBob * 0.4];
      chest = [0.19, sweep * 0.012, 0.19];
      radii = [0.16, 0.155, 0.152];
      head = [0.30, sweep * 0.032, 0.30 + sniffBob];
      headYaw = sweep * 0.28;
      headPitch = -0.32 + sniffBob * 2.0;
      headRoll = sweep * 0.06;
      earSwivel = [0.14 + sweep * 0.08, 0.14 - sweep * 0.08];
      pupilScale = 1.14;
      shadowInfo = [0.64, 0.38];
      if (walking) {
        legs.bl = fourBeatLeg(phase, 0.00, -0.17, -0.105, 0.29, 0.120, 0.070, true);
        legs.fl = fourBeatLeg(phase, 0.25,  0.17, -0.095, 0.19, 0.110, 0.062, false);
        legs.br = fourBeatLeg(phase, 0.50, -0.17,  0.105, 0.29, 0.120, 0.070, true);
        legs.fr = fourBeatLeg(phase, 0.75,  0.17,  0.095, 0.19, 0.110, 0.062, false);
      } else {
        legs.fl = [[0.18, -0.095, 0.19], [0.22, -0.10, 0.11], [0.24, -0.095, 0.055]];
        legs.fr = [[0.18,  0.095, 0.19], [0.22,  0.10, 0.11], [0.24,  0.095, 0.055]];
        legs.bl = [[-0.18, -0.11, 0.28], [-0.21, -0.115, 0.15], [-0.18, -0.11, 0.055]];
        legs.br = [[-0.18,  0.11, 0.28], [-0.21,  0.115, 0.15], [-0.18,  0.11, 0.055]];
      }
      tail = [
        [-0.29, 0.0, 0.33],
        [-0.38, sweep * 0.04, 0.48],
        [-0.40, sweep * 0.09, 0.63],
        [-0.33, sweep * 0.13, 0.74],
        [-0.23, sweep * 0.15, 0.80],
      ];
    } else if (action === 'drool') {
      // Excited starry-eyed anticipation for dried fish!
      const bounce = Math.abs(Math.sin(p * 3.0)) * 0.022;
      const knead = Math.sin(p * 6.0) * 0.04;
      rump = [-0.14, 0.0, 0.20];
      mid = [0.0, 0.0, 0.28 + bounce * 0.5];
      chest = [0.14, 0.0, 0.36 + bounce * 0.8];
      radii = [0.185, 0.165, 0.155];
      head = [0.20, 0.0, 0.54 + bounce];
      headPitch = 0.06;
      headRoll = Math.sin(p * 2.0) * 0.08;
      earSwivel = [0.18, 0.18];
      eyeMode = 5;
      mouthOpen = 0.90;
      mouthMode = 2;
      blush = 0.44;
      shadowInfo = [0.60, 0.40];
      legs.fl = [[0.12, -0.09, 0.34], [0.18, -0.095, 0.19 + Math.max(0, knead)], [0.21, -0.085, 0.055 + Math.max(0, knead)]];
      legs.fr = [[0.12,  0.09, 0.34], [0.18,  0.095, 0.19 + Math.max(0, -knead)], [0.21,  0.085, 0.055 + Math.max(0, -knead)]];
      legs.bl = [[-0.14, -0.115, 0.18], [-0.09, -0.135, 0.11], [-0.01, -0.125, 0.055]];
      legs.br = [[-0.14,  0.115, 0.18], [-0.09,  0.135, 0.11], [-0.01,  0.125, 0.055]];
      tail = [
        [-0.23, 0.06, 0.20],
        [-0.35, 0.16 + Math.sin(p * 4) * 0.06, 0.35],
        [-0.36, 0.25 + Math.sin(p * 4 - 0.8) * 0.10, 0.53],
        [-0.29, 0.28 + Math.sin(p * 4 - 1.5) * 0.13, 0.68],
        [-0.19, 0.29 + Math.sin(p * 4 - 2.0) * 0.14, 0.77],
      ];
    }

    // Apply per-breed silhouette proportions (black = 1.0 identity)
    if (peekMode === 0) {
      radii[0] *= coat.bodyScale[0];
      radii[1] *= coat.bodyScale[1];
      radii[2] *= coat.bodyScale[2];
      for (let i = 0; i < 4; i++) legRadii[i] *= coat.legScale;
    }

    // Shift body/head/hips for shorter/taller legs ONLY on idle/walk/run (never alters swat paw alignment)
    if (coat.legDrop !== 0.0 && (action === 'idle' || action === 'walk' || action === 'run')) {
      rump[2] += coat.legDrop;
      mid[2] += coat.legDrop;
      chest[2] += coat.legDrop;
      head[2] += coat.legDrop;
      for (const k of ['fl', 'fr', 'bl', 'br']) {
        legs[k][0][2] += coat.legDrop;
        legs[k][1][2] += coat.legDrop * 0.5;
      }
      for (let i = 0; i < tail.length; i++) tail[i][2] += coat.legDrop;
    }

    // Apply orthogonal independent 10-expression layer (or subtle breed personality when auto)
    const exprName = state.expr && state.expr !== 'auto' ? state.expr : '';
    const exprCfg = exprName && EXPRESSIONS[exprName];
    if (exprCfg) {
      if (exprCfg.eyeMode >= 0) eyeMode = exprCfg.eyeMode;
      upperLid = exprCfg.upperLid;
      browTilt = exprCfg.browTilt;
      pupilScale = exprCfg.pupilScale;
      earFold = Math.max(earFold, exprCfg.earFold);
      earSwivel = [exprCfg.earSwivel[0], exprCfg.earSwivel[1]];
      headRoll += exprCfg.headRoll;
      headPitch += exprCfg.headPitch;
      if (mouthOpen < 0.5) mouthMode = exprCfg.mouthMode;
      blush = Math.max(blush, exprCfg.blush);
    } else if (
      eyeMode === 0 &&
      !['sleep', 'lie', 'fall', 'roll', 'meow', 'purr', 'wake', 'feed', 'groom'].includes(action)
    ) {
      upperLid = Math.max(upperLid, coat.baseLid);
      browTilt += coat.baseBrow;
      headPitch += coat.basePitch;
    }

    return {
      rump, mid, chest, radii, head, headYaw, headPitch, headRoll,
      earFold, earSwivel, eyeMode, upperLid, browTilt, pupilScale, blush,
      mouthMode, mouthOpen, showSpinner, curledBall, ballSpin, peekMode, shadowInfo,
      legs, legRadii, tail,
    };
  }

  drawOverlays(c, state, heading, pose) {
    const action = state.action || 'idle';
    const coat = COATS[state.coat] || COATS.black;
    const phase = Number.isFinite(state.phase) ? clamp(state.phase, 0, 0.9999) : 0;
    const headSc = this.projectToScreen(pose.head, heading);
    const scPx = this.w / 384;

    c.save();
    if (action === 'meow') {
      const bounce = Math.sin(Math.min(1, phase * 1.4) * Math.PI);
      const sc = (0.90 + 0.10 * bounce) * scPx;
      const cx = clamp(headSc.x + 56 * scPx, 120 * scPx, this.w - 92 * scPx);
      const cy = Math.max(42 * scPx, headSc.y - (108 + bounce * 5) * scPx);
      const pw = 152;
      const ph = 50;

      c.translate(cx, cy);
      c.scale(sc, sc);
      c.fillStyle = '#ffffff';
      c.strokeStyle = '#1e1a1e';
      c.lineWidth = 6.0;
      c.lineJoin = 'round';
      c.beginPath();
      c.arc(-28, ph / 2 + 10, 6.5, 0, Math.PI * 2);
      c.fill();
      c.stroke();
      c.beginPath();
      c.arc(-39, ph / 2 + 21, 4.0, 0, Math.PI * 2);
      c.fill();
      c.stroke();

      drawRoundRect(c, -pw / 2, -ph / 2, pw, ph, 25);
      c.fill();
      c.stroke();
      c.fillStyle = '#181418';
      c.font = '900 28px "Segoe UI", "Arial Rounded MT Bold", system-ui, sans-serif';
      c.textAlign = 'center';
      c.textBaseline = 'middle';
      c.fillText('MEOW!', 0, 2);
    } else if (action === 'left' || action === 'right' || action === 'both') {
      if (phase >= 0.05 && phase <= 0.80) {
        const t = (phase - 0.05) / 0.75;
        const pop = Math.sin(t * Math.PI);
        const drawBurstAt = (localPaw, fallbackDir) => {
          const ps = this.projectToScreen(localPaw, heading);
          const dx = ps.x - headSc.x;
          const dirSign = Math.abs(dx) < 6 * scPx ? fallbackDir : (dx < 0 ? -1 : 1);
          c.save();
          c.translate(ps.x, ps.y);
          c.scale(scPx, scPx);
          c.globalAlpha = Math.max(0.25, pop);
          for (const a of [-0.55, 0.0, 0.55]) {
            const ang = dirSign < 0 ? Math.PI - a : a;
            const r0 = 10 + t * 10;
            const r1 = r0 + 22 + pop * 10;
            c.lineCap = 'round';
            c.strokeStyle = '#ffffff';
            c.lineWidth = 10;
            c.beginPath();
            c.moveTo(Math.cos(ang) * r0, Math.sin(ang) * r0);
            c.lineTo(Math.cos(ang) * r1, Math.sin(ang) * r1);
            c.stroke();
            c.strokeStyle = '#221d20';
            c.lineWidth = 4.8;
            c.beginPath();
            c.moveTo(Math.cos(ang) * r0, Math.sin(ang) * r0);
            c.lineTo(Math.cos(ang) * r1, Math.sin(ang) * r1);
            c.stroke();
          }
          c.restore();
        };
        const dir = Math.cos(heading) >= 0 ? 1 : -1;
        if (action === 'left' || action === 'both') {
          const pL = action === 'both'
            ? [pose.legs.fl[2][0], pose.legs.fl[2][1] - 0.16, pose.legs.fl[2][2]]
            : pose.legs.fl[2];
          drawBurstAt(pL, dir);
        }
        if (action === 'right' || action === 'both') {
          const pR = action === 'both'
            ? [pose.legs.fr[2][0], pose.legs.fr[2][1] + 0.16, pose.legs.fr[2][2]]
            : pose.legs.fr[2];
          drawBurstAt(pR, dir);
        }
      }
    } else if (action === 'purr') {
      const p1 = (phase * 1.6) % 1;
      const p2 = (phase * 1.6 + 0.5) % 1;
      drawHeart(c, headSc.x - 62 * scPx, headSc.y - (84 + p1 * 24) * scPx, 20 * scPx, '#f5c242');
      drawHeart(c, headSc.x + 56 * scPx, headSc.y - (90 + p2 * 24) * scPx, 18 * scPx, '#f287a4');
      const wiggle = Math.sin(phase * Math.PI * 6) * 3.5;
      c.save();
      c.scale(scPx, scPx);
      c.strokeStyle = '#8b8388';
      c.lineWidth = 4.2;
      c.lineCap = 'round';
      for (const side of [-1, 1]) {
        c.beginPath();
        c.arc(192 + side * (94 + wiggle * side), 208, 16, side < 0 ? 2.4 : -0.74, side < 0 ? 3.88 : 0.74);
        c.stroke();
        c.beginPath();
        c.arc(192 + side * (108 + wiggle * side), 208, 16, side < 0 ? 2.4 : -0.74, side < 0 ? 3.88 : 0.74);
        c.stroke();
      }
      c.restore();
    } else if (action === 'fall') {
      const stars = [
        { ox: -38, oy: -66, off: 0, sz: 28 },
        { ox: 0, oy: -82, off: 0.33, sz: 34 },
        { ox: 38, oy: -62, off: 0.66, sz: 24 },
      ];
      for (const st of stars) {
        const a = (phase * 2 + st.off) * Math.PI * 2;
        const sx = headSc.x + (st.ox + Math.cos(a) * 10) * scPx;
        const sy = headSc.y + (st.oy + Math.sin(a) * 5) * scPx;
        c.font = `900 ${Math.round(st.sz * scPx)}px "Segoe UI", system-ui, sans-serif`;
        c.textAlign = 'center';
        c.textBaseline = 'middle';
        c.lineWidth = 6.5 * scPx;
        c.strokeStyle = '#ffffff';
        c.strokeText('✦', sx, sy);
        c.fillStyle = '#f6c331';
        c.fillText('✦', sx, sy);
      }
    } else if (action === 'sleep') {
      const zs = [
        { ch: 'z', off: 0, x: this.w * 0.63, y: 170 * scPx, sz: 26 },
        { ch: 'z', off: 0.33, x: this.w * 0.71, y: 136 * scPx, sz: 34 },
        { ch: 'Z', off: 0.66, x: this.w * 0.79, y: 98 * scPx, sz: 44 },
      ];
      for (const z of zs) {
        const p = (phase + z.off) % 1;
        c.globalAlpha = Math.max(0.2, Math.sin(p * Math.PI));
        c.font = `900 ${Math.round(z.sz * scPx)}px "Segoe UI", system-ui, sans-serif`;
        c.textAlign = 'center';
        c.textBaseline = 'middle';
        c.lineWidth = 7 * scPx;
        c.strokeStyle = '#ffffff';
        c.strokeText(z.ch, z.x, z.y - p * 26 * scPx);
        c.fillStyle = '#5a6872';
        c.fillText(z.ch, z.x, z.y - p * 26 * scPx);
      }
    } else if (action === 'feed') {
      const mSc = this.projectToScreen([0.38, 0.0, 0.18], heading);
      const showInlineFish = !(state.activeToy === 'fish' && !state.fixed);
      if (showInlineFish && phase < 0.45) {
        const drop = phase < 0.10 ? Math.min(1, phase / 0.10) : 1;
        const bite = phase < 0.10 ? 0 : Math.min(1, (phase - 0.10) / 0.34);
        drawDetailedFish(c, {
          x: mSc.x + 8 * scPx,
          y: mSc.y + 4 * scPx,
          scale: scPx * 1.48,
          bite,
          timeSec: phase * 4.4,
          dropOffset: (1 - drop) * 54 * scPx,
          showAroma: phase < 0.15,
          showCrumbs: phase >= 0.10,
        });
      }
      if (phase >= 0.10 && phase < 0.44) {
        c.fillStyle = '#fde68a';
        for (let i = 0; i < 3; i++) {
          const a = phase * 28 + i * 2.1;
          const r = (14 + ((phase * 11 + i * 0.3) % 1) * 14) * scPx;
          c.beginPath();
          c.arc(mSc.x + Math.cos(a) * r, mSc.y + Math.sin(a) * r * 0.65, 3.2 * scPx, 0, Math.PI * 2);
          c.fill();
        }
      }
      if (phase >= 0.64 && phase < 0.94) {
        // Twinkling clean-groom sparkles beside freshly licked paw / cheek
        const spA = 0.75 + 0.25 * Math.sin(phase * 30);
        const spB = 0.75 + 0.25 * Math.cos(phase * 26);
        const drawCleanSpark = (sx, sy, sz) => {
          c.save();
          c.font = `900 ${Math.round(sz * scPx)}px "Segoe UI", system-ui, sans-serif`;
          c.textAlign = 'center';
          c.textBaseline = 'middle';
          c.lineWidth = 4.5 * scPx;
          c.strokeStyle = '#ffffff';
          c.strokeText('✦', sx, sy);
          c.fillStyle = '#fbbf24';
          c.fillText('✦', sx, sy);
          c.restore();
        };
        drawCleanSpark(headSc.x - 86 * scPx, headSc.y - 52 * scPx, 22 * spA);
        drawCleanSpark(headSc.x + 68 * scPx, headSc.y - 52 * scPx, 18 * spB);
      }
      if (phase >= 0.90) {
        const t = (phase - 0.90) / 0.10;
        drawHeart(c, headSc.x - 50 * scPx, headSc.y - (78 + t * 28) * scPx, 19 * scPx, '#f287a4');
        drawHeart(c, headSc.x + 50 * scPx, headSc.y - (86 + t * 24) * scPx, 16 * scPx, '#f5c242');
        c.save();
        c.translate(clamp(headSc.x + 48 * scPx, 95 * scPx, this.w - 75 * scPx), Math.max(40 * scPx, headSc.y - 98 * scPx));
        c.scale(scPx, scPx);
        c.fillStyle = '#ffffff';
        c.strokeStyle = '#1e1a1e';
        c.lineWidth = 5;
        drawRoundRect(c, -48, -22, 96, 44, 22);
        c.fill();
        c.stroke();
        c.fillStyle = '#181418';
        c.font = '900 22px "Segoe UI", system-ui, sans-serif';
        c.textAlign = 'center';
        c.textBaseline = 'middle';
        c.fillText('YUM!', 0, 1);
        c.restore();
      }
    } else if (action === 'groom') {
      if ((phase >= 0.42 && phase < 0.60) || (phase >= 0.74 && phase < 0.94)) {
        const spA = 0.75 + 0.25 * Math.sin(phase * 32);
        const spB = 0.75 + 0.25 * Math.cos(phase * 28);
        const drawCleanSpark = (sx, sy, sz) => {
          c.save();
          c.font = `900 ${Math.round(sz * scPx)}px "Segoe UI", system-ui, sans-serif`;
          c.textAlign = 'center';
          c.textBaseline = 'middle';
          c.lineWidth = 4.5 * scPx;
          c.strokeStyle = '#ffffff';
          c.strokeText('✦', sx, sy);
          c.fillStyle = '#fbbf24';
          c.fillText('✦', sx, sy);
          c.restore();
        };
        drawCleanSpark(headSc.x - 86 * scPx, headSc.y - 52 * scPx, 22 * spA);
        drawCleanSpark(headSc.x + 68 * scPx, headSc.y - 52 * scPx, 18 * spB);
      }
      if (phase >= 0.88) {
        const t = (phase - 0.88) / 0.12;
        drawHeart(c, headSc.x - 46 * scPx, headSc.y - (74 + t * 24) * scPx, 17 * scPx, '#f287a4');
        drawHeart(c, headSc.x + 48 * scPx, headSc.y - (82 + t * 20) * scPx, 14 * scPx, '#f5c242');
      }
    } else if (action === 'pounce' && phase >= 0.60 && phase <= 0.88) {
      const t = (phase - 0.60) / 0.28;
      const pawSc = this.projectToScreen([0.46, 0.0, 0.06], heading);
      c.save();
      c.globalAlpha = 1 - t;
      c.strokeStyle = '#f59e0b';
      c.lineWidth = 5.5 * scPx;
      c.lineCap = 'round';
      for (let i = 0; i < 6; i++) {
        const a = -Math.PI * 0.9 + (i / 5) * Math.PI * 1.8;
        const r0 = (22 + t * 22) * scPx;
        const r1 = (42 + t * 30) * scPx;
        c.beginPath();
        c.moveTo(pawSc.x + Math.cos(a) * r0, pawSc.y + Math.sin(a) * r0 * 0.65);
        c.lineTo(pawSc.x + Math.cos(a) * r1, pawSc.y + Math.sin(a) * r1 * 0.65);
        c.stroke();
      }
      c.restore();
    } else if (action === 'sniff') {
      const noseSc = this.projectToScreen([pose.head[0] + 0.16, pose.head[1], pose.head[2] - 0.05], heading);
      c.save();
      c.strokeStyle = '#60a5fa';
      c.lineWidth = 4.2 * scPx;
      c.lineCap = 'round';
      for (let i = 0; i < 2; i++) {
        const u = (phase * 2 + i * 0.5) % 1;
        const sx = noseSc.x + (10 + u * 26) * scPx;
        const sy = noseSc.y - (6 + u * 18 - i * 10) * scPx;
        c.globalAlpha = (1 - u) * 0.92;
        c.beginPath();
        c.moveTo(sx - 8 * scPx, sy);
        c.quadraticCurveTo(sx, sy - 8 * scPx, sx + 8 * scPx, sy);
        c.stroke();
      }
      c.restore();
    } else if (action === 'drool') {
      // Animated glistening drool teardrop + twin golden sparkle stars beside cheeks
      const mouthSc = this.projectToScreen([pose.head[0] + 0.20, pose.head[1] + 0.04, pose.head[2] - 0.11], heading);
      const drip = (phase * 2.0) % 1;
      const dropLen = (14 + drip * 26) * scPx;
      c.save();
      c.fillStyle = '#bae6fd';
      c.strokeStyle = '#0284c7';
      c.lineWidth = 2.8 * scPx;
      c.beginPath();
      c.moveTo(mouthSc.x - 4.5 * scPx, mouthSc.y);
      c.quadraticCurveTo(mouthSc.x - 7.5 * scPx, mouthSc.y + dropLen, mouthSc.x, mouthSc.y + dropLen + 7 * scPx);
      c.quadraticCurveTo(mouthSc.x + 7.5 * scPx, mouthSc.y + dropLen, mouthSc.x + 4.5 * scPx, mouthSc.y);
      c.closePath();
      c.fill();
      c.stroke();
      // White glossy highlight inside drool drop
      c.fillStyle = '#ffffff';
      c.beginPath();
      c.ellipse(mouthSc.x - 2 * scPx, mouthSc.y + dropLen * 0.72, 2.2 * scPx, 4.5 * scPx, 0, 0, Math.PI * 2);
      c.fill();

      // Sparkle stars near cheeks
      const drawSpark = (sx, sy, rad) => {
        c.save();
        c.translate(sx, sy);
        c.fillStyle = '#facc15';
        c.strokeStyle = '#ffffff';
        c.lineWidth = 3.2 * scPx;
        c.beginPath();
        c.moveTo(0, -rad);
        c.quadraticCurveTo(rad * 0.16, -rad * 0.16, rad, 0);
        c.quadraticCurveTo(rad * 0.16, rad * 0.16, 0, rad);
        c.quadraticCurveTo(-rad * 0.16, rad * 0.16, -rad, 0);
        c.quadraticCurveTo(-rad * 0.16, -rad * 0.16, 0, -rad);
        c.closePath();
        c.stroke();
        c.fill();
        c.restore();
      };
      const spPulse = 0.88 + 0.18 * Math.sin(phase * Math.PI * 4);
      drawSpark(headSc.x - 76 * scPx, headSc.y - 42 * scPx, 17 * scPx * spPulse);
      drawSpark(headSc.x + 74 * scPx, headSc.y - 54 * scPx, 14 * scPx * (1.88 - spPulse));
      c.restore();
    }

    // Floating Right-Hold + Wheel toy selector pill (or short confirm toast)
    if (state.toyMenuOpen || state.toyToast) {
      const items = [
        { id: 'none', label: '🐾 跟随' },
        { id: 'laser', label: '🔴 激光' },
        { id: 'fish', label: '🐟 鱼干' },
      ];
      const curIdx = Math.max(0, items.findIndex((it) => it.id === (state.activeToy || 'none')));
      const pillText = state.toyMenuOpen ? items[curIdx].label : String(state.toyToast || '');
      const pillW = state.toyMenuOpen ? 188 * scPx : 162 * scPx;
      const pillH = state.toyMenuOpen ? 56 * scPx : 44 * scPx;
      const px = this.w * 0.5;
      const py = clamp(headSc.y - 108 * scPx, pillH * 0.5 + 10 * scPx, this.h * 0.30);

      c.save();
      c.translate(px, py);
      c.fillStyle = 'rgba(24, 24, 30, 0.90)';
      c.strokeStyle = 'rgba(255, 255, 255, 0.92)';
      c.lineWidth = 4.5 * scPx;
      drawRoundRect(c, -pillW / 2, -pillH / 2, pillW, pillH, pillH / 2);
      c.fill();
      c.stroke();

      c.fillStyle = '#ffffff';
      c.font = `700 ${Math.round(24 * scPx)}px "Microsoft YaHei UI", "Segoe UI", system-ui, sans-serif`;
      c.textAlign = 'center';
      c.textBaseline = 'middle';
      c.fillText(pillText, 0, state.toyMenuOpen ? -6 * scPx : 1 * scPx);

      if (state.toyMenuOpen) {
        for (let i = 0; i < 3; i++) {
          const dx = (i - 1) * 18 * scPx;
          c.fillStyle = i === curIdx ? '#facc15' : 'rgba(255,255,255,0.40)';
          c.beginPath();
          c.arc(dx, 16 * scPx, (i === curIdx ? 5.2 : 3.8) * scPx, 0, Math.PI * 2);
          c.fill();
        }
      }
      c.restore();
    }

    // Legacy inline laser dot strictly for Control Panel studio mat / URL preview (desktop uses separate toy window)
    const laserKey = state.inlineLaser ? (state.laserDot || 'none') : 'none';
    if (laserKey !== 'none' && action !== 'sleep' && action !== 'peek') {
      const lMap = {
        red:   { core: '#ff3048', glow: 'rgba(255,48,72,0.52)' },
        green: { core: '#22e568', glow: 'rgba(34,229,104,0.52)' },
        amber: { core: '#ffbb1f', glow: 'rgba(255,187,31,0.52)' },
      };
      const lc = lMap[laserKey] || lMap.red;
      const cdx = Number.isFinite(state.cursorDx) ? clamp(state.cursorDx, -0.84, 0.84) : 0.42;
      const cdy = Number.isFinite(state.cursorDy) ? clamp(state.cursorDy, -0.84, 0.84) : 0.14;
      const lx = (0.5 + cdx * 0.5) * this.w;
      const ly = (0.5 + cdy * 0.5) * this.h;
      const pulse = 1.0 + 0.14 * Math.sin((typeof performance !== 'undefined' ? performance.now() : 0) * 0.012);
      const rg = c.createRadialGradient(lx, ly, 1, lx, ly, 18 * scPx * pulse);
      rg.addColorStop(0, '#ffffff');
      rg.addColorStop(0.28, lc.core);
      rg.addColorStop(0.62, lc.glow);
      rg.addColorStop(1, 'rgba(0,0,0,0)');
      c.fillStyle = rg;
      c.beginPath();
      c.arc(lx, ly, 18 * scPx * pulse, 0, Math.PI * 2);
      c.fill();
    }
    c.restore();
  }

  clonePose(p) {
    return {
      rump: [...p.rump],
      mid: [...p.mid],
      chest: [...p.chest],
      radii: [...p.radii],
      head: [...p.head],
      headYaw: p.headYaw,
      headPitch: p.headPitch,
      headRoll: p.headRoll,
      earFold: p.earFold,
      earSwivel: [...p.earSwivel],
      eyeMode: p.eyeMode,
      upperLid: p.upperLid,
      browTilt: p.browTilt,
      pupilScale: p.pupilScale,
      blush: p.blush,
      mouthMode: p.mouthMode,
      mouthOpen: p.mouthOpen,
      showSpinner: p.showSpinner,
      curledBall: p.curledBall,
      ballSpin: p.ballSpin,
      peekMode: p.peekMode,
      shadowInfo: [...p.shadowInfo],
      legs: {
        fl: p.legs.fl.map((j) => [...j]),
        fr: p.legs.fr.map((j) => [...j]),
        bl: p.legs.bl.map((j) => [...j]),
        br: p.legs.br.map((j) => [...j]),
      },
      legRadii: [...p.legRadii],
      tail: p.tail.map((j) => [...j]),
    };
  }

  stepCloth(state, heading, dt) {
    const action = state.action || 'idle';
    const phase = Number.isFinite(state.phase) ? clamp(state.phase, 0, 0.9999) : 0;
    const p = phase * Math.PI * 2;
    const gait = Number.isFinite(state.gait) ? state.gait : 1.0;

    let targetWind = 0.16;
    let targetLift = 0.01;
    if (action === 'run') {
      targetWind = 1.05;
      targetLift = 0.13 + Math.sin(p - 0.9) * 0.035;
    } else if (action === 'walk') {
      targetWind = 0.45 * clamp(gait, 0.7, 1.6);
      targetLift = 0.045 + Math.sin(p * 2.0 - 0.8) * 0.015;
    } else if (action === 'stretch') {
      targetWind = 0.65 * clamp(gait, 0.25, 1.5);
      targetLift = 0.06;
    } else if (action === 'fall') {
      targetWind = 0.95;
      targetLift = 0.16;
    } else if (action === 'left' || action === 'right' || action === 'both' || action === 'wake') {
      targetWind = 0.40;
      targetLift = 0.04;
    } else if (action === 'lie' || action === 'sleep') {
      targetWind = 0.02;
      targetLift = -0.02;
    }

    const c = this.cloth;
    if (state.fixed) {
      c.wind = targetWind;
      c.lift = targetLift;
      c.sway = Number.isFinite(state.clothSway)
        ? clamp(state.clothSway, -1.0, 1.0)
        : Math.sin(p) * targetWind * 0.32;
      c.wavePhase = p * 2.0;
      c.prevHeading = heading;
      return c;
    }

    const safeDt = clamp(dt, 0.001, 0.05);
    const fW = 1 - Math.exp(-7.5 * safeDt);
    c.wind += (targetWind - c.wind) * fW;
    // Spring-damper lift for buoyant settling
    const lAcc = (targetLift - c.lift) * 48.0 - c.liftVel * 8.5;
    c.liftVel += lAcc * safeDt;
    c.lift = clamp(c.lift + c.liftVel * safeDt, -0.04, 0.22);

    // Turning inertia whips cape & scarf outward
    let angVel = 0;
    if (c.prevHeading !== null && Number.isFinite(heading)) {
      let dH = heading - c.prevHeading;
      while (dH > Math.PI) dH -= Math.PI * 2;
      while (dH < -Math.PI) dH += Math.PI * 2;
      angVel = dH / safeDt;
    }
    c.prevHeading = heading;
    const targetSway = clamp(-angVel * 0.14, -1.0, 1.0);
    const sAcc = (targetSway - c.sway) * 42.0 - c.swayVel * 6.5;
    c.swayVel += sAcc * safeDt;
    c.sway = clamp(c.sway + c.swayVel * safeDt, -1.0, 1.0);

    c.wavePhase = (c.wavePhase + safeDt * (3.6 + c.wind * 10.5)) % (Math.PI * 200);
    return c;
  }

  stepGaze(state, dt) {
    const action = state.action || 'idle';
    const rawX = Number.isFinite(state.eyeLookX) ? clamp(state.eyeLookX, -1, 1) : 0;
    const rawY = Number.isFinite(state.eyeLookY) ? clamp(state.eyeLookY, -1, 1) : 0;
    const isInteractiveStandby = action === 'sit' && state.activeToy && state.activeToy !== 'none' && !state.toyMenuOpen;
    const isPerched = action === 'lie' || action === 'peek' || isInteractiveStandby;
    const hasGaze = Math.hypot(rawX, rawY) > 0.03;
    const targetYaw = isPerched
      ? (Number.isFinite(state.headYaw) && Math.abs(state.headYaw) > 0.001
          ? clamp(state.headYaw, -0.62, 0.62)
          : (hasGaze ? clamp(-rawX * 0.56, -0.56, 0.56) : 0))
      : 0;
    const targetPitch = isPerched ? ((action === 'lie' ? -0.04 : 0.02) - rawY * 0.24) : 0;
    const targetRoll = isPerched ? (rawX * 0.11) : 0;

    const g = this.gaze;
    g.targetEyeX = rawX;
    g.targetEyeY = rawY;
    g.targetYaw = targetYaw;
    g.targetPitch = targetPitch;
    g.targetRoll = targetRoll;
    g.active = isPerched;

    if (state.fixed) {
      g.eyeX = rawX;
      g.eyeY = rawY;
      g.yaw = targetYaw;
      g.pitch = targetPitch;
      g.roll = targetRoll;
      g.leanX = rawX;
      g.leanY = rawY;
      g.yawVel = 0;
      g.pitchVel = 0;
      g.rollVel = 0;
      g.earLag = 0;
      g.energy = 0;
      return g;
    }

    const safeDt = clamp(dt, 0.001, 0.04);
    const fEye = 1 - Math.exp(-30 * safeDt);
    const dEye = Math.hypot(rawX - g.eyeX, rawY - g.eyeY);
    g.eyeX += (rawX - g.eyeX) * fEye;
    g.eyeY += (rawY - g.eyeY) * fEye;
    g.energy = clamp(g.energy * Math.exp(-3.2 * safeDt) + dEye * 2.4, 0, 1);

    // 2nd-order damped springs: head follows eyes with plush settle (~4-5% overshoot, zero servo stiffness).
    const yAcc = (targetYaw - g.yaw) * 110 - g.yawVel * 16.2;
    g.yawVel = clamp(g.yawVel + yAcc * safeDt, -5.0, 5.0);
    g.yaw = clamp(g.yaw + g.yawVel * safeDt, -0.66, 0.66);

    const pAcc = (targetPitch - g.pitch) * 110 - g.pitchVel * 16.2;
    g.pitchVel = clamp(g.pitchVel + pAcc * safeDt, -4.0, 4.0);
    g.pitch = clamp(g.pitch + g.pitchVel * safeDt, -0.45, 0.45);

    const rAcc = (targetRoll - g.roll) * 72 - g.rollVel * 13.5;
    g.rollVel = clamp(g.rollVel + rAcc * safeDt, -3.5, 3.5);
    g.roll = clamp(g.roll + g.rollVel * safeDt, -0.32, 0.32);

    const fLean = 1 - Math.exp(-8.5 * safeDt);
    const targetLeanX = isPerched ? rawX : 0;
    const targetLeanY = isPerched ? rawY : 0;
    g.leanX += (targetLeanX - g.leanX) * fLean;
    g.leanY += (targetLeanY - g.leanY) * fLean;
    g.earLag = clamp(-g.yawVel * 0.055, -0.14, 0.14);
    return g;
  }

  isSettling() {
    const g = this.gaze;
    if (!g) return false;
    return (
      Math.abs(g.eyeX - g.targetEyeX) > 0.003 ||
      Math.abs(g.eyeY - g.targetEyeY) > 0.003 ||
      (g.active && (
        Math.abs(g.yawVel) > 0.006 ||
        Math.abs(g.pitchVel) > 0.006 ||
        Math.abs(g.rollVel) > 0.006 ||
        Math.abs(g.yaw - g.targetYaw) > 0.003 ||
        Math.abs(g.pitch - g.targetPitch) > 0.003 ||
        Math.abs(g.leanX - g.targetEyeX) > 0.005 ||
        g.energy > 0.03
      ))
    );
  }

  blendPose(target, state, dt) {
    if (
      state.fixed ||
      !this.currentPose ||
      this.currentPose.curledBall !== target.curledBall ||
      this.currentPose.peekMode !== target.peekMode
    ) {
      this.currentPose = this.clonePose(target);
      return this.currentPose;
    }

    const action = state.action || 'idle';
    const isInteractiveStandby = action === 'sit' && state.activeToy && state.activeToy !== 'none' && !state.toyMenuOpen;
    const isPerched = action === 'lie' || action === 'peek' || isInteractiveStandby;
    const rate = ['left', 'right', 'both', 'meow'].includes(action)
      ? 26
      : ['stretch', 'feed', 'groom'].includes(action)
        ? 18
        : isPerched
          ? 14
          : 12;
    const f = 1 - Math.exp(-rate * dt);
    const lerpArr = (a, b) => {
      for (let i = 0; i < a.length; i++) a[i] += (b[i] - a[i]) * f;
    };
    const cur = this.currentPose;
    lerpArr(cur.rump, target.rump);
    lerpArr(cur.mid, target.mid);
    lerpArr(cur.chest, target.chest);
    lerpArr(cur.radii, target.radii);
    lerpArr(cur.head, target.head);
    if (isPerched) {
      // Never double-filter the 2nd-order gaze spring with a 1st-order lerp.
      cur.headYaw = target.headYaw;
      cur.headPitch = target.headPitch;
      cur.headRoll = target.headRoll;
    } else {
      cur.headYaw += (target.headYaw - cur.headYaw) * f;
      cur.headPitch += (target.headPitch - cur.headPitch) * f;
      cur.headRoll += (target.headRoll - cur.headRoll) * f;
    }
    cur.earFold += (target.earFold - cur.earFold) * f;
    lerpArr(cur.earSwivel, target.earSwivel);
    cur.upperLid += (target.upperLid - cur.upperLid) * f;
    cur.browTilt += (target.browTilt - cur.browTilt) * f;
    cur.pupilScale += (target.pupilScale - cur.pupilScale) * f;
    cur.blush += (target.blush - cur.blush) * f;
    lerpArr(cur.shadowInfo, target.shadowInfo);
    lerpArr(cur.legRadii, target.legRadii);
    for (const k of ['fl', 'fr', 'bl', 'br']) {
      for (let i = 0; i < 3; i++) lerpArr(cur.legs[k][i], target.legs[k][i]);
    }
    for (let i = 0; i < 5; i++) lerpArr(cur.tail[i], target.tail[i]);

    cur.eyeMode = target.eyeMode;
    cur.mouthMode = target.mouthMode;
    cur.mouthOpen = target.mouthOpen;
    cur.showSpinner = target.showSpinner;
    cur.curledBall = target.curledBall;
    cur.ballSpin = target.ballSpin;
    cur.peekMode = target.peekMode;
    return cur;
  }

  draw(state) {
    if (!this.ready) return null;
    this.syncSize();
    const gl = this.gl;
    const coat = COATS[state.coat] || COATS.black;
    const hat = state.hat === 'a' ? 1 : state.hat === 'b' ? 2 : 0;
    const glasses = state.glasses === 'a' ? 1 : state.glasses === 'b' ? 2 : 0;
    const neck = state.neck === 'a' ? 1 : state.neck === 'b' ? 2 : 0;
    const clothes = state.clothes === 'a' ? 1 : state.clothes === 'b' ? 2 : 0;
    const socks = state.socks === 'a' ? 1 : state.socks === 'b' ? 2 : 0;
    const needOutfits = (hat | glasses | neck | clothes | socks) !== 0;
    if (needOutfits && !this.progOutfits) {
      try {
        this.progOutfits = this.compileProgram(true);
      } catch (err) {
        console.error('SdfCat outfit shader init failed:', err);
        this.progOutfits = this.progBase;
      }
    }
    const active = needOutfits ? this.progOutfits : this.progBase;
    const u = active.u;
    const heading = Number.isFinite(state.heading)
      ? state.heading
      : DIR8_TO_HEADING[Math.max(0, Math.min(7, Number(state.direction) || 6))];
    const now = typeof performance !== 'undefined' ? performance.now() : Date.now();
    const dt = this.lastTime > 0 ? clamp((now - this.lastTime) / 1000, 0.001, 0.05) : 0.016;
    this.lastTime = now;
    this.lastDt = dt;
    const gaze = this.stepGaze(state, dt);
    const pose = this.blendPose(this.buildPose(state, gaze), state, dt);

    gl.viewport(0, 0, this.w, this.h);
    gl.clearColor(0, 0, 0, 0);
    gl.clear(gl.COLOR_BUFFER_BIT);
    gl.useProgram(active.prog);

    gl.uniform2f(u.res, this.w, this.h);
    gl.uniform1i(u.zero, 0);
    gl.uniform1f(u.heading, heading);
    gl.uniform1f(u.phase, Number.isFinite(state.phase) ? clamp(state.phase, 0, 0.9999) : 0);
    gl.uniform1i(u.eyeMode, pose.eyeMode);
    gl.uniform1f(u.mouthOpen, pose.mouthOpen);
    gl.uniform1i(u.mouthMode, pose.mouthMode);
    gl.uniform1f(u.upperLid, pose.upperLid);
    gl.uniform1f(u.browTilt, pose.browTilt);
    gl.uniform1f(u.pupilScale, pose.pupilScale);
    gl.uniform1f(u.blush, pose.blush);
    gl.uniform2fv(u.earSwivel, pose.earSwivel);
    gl.uniform1f(u.showSpinner, pose.showSpinner);
    gl.uniform1i(u.curledBall, pose.curledBall);
    gl.uniform1f(u.ballSpin, pose.ballSpin);
    gl.uniform1i(u.peekMode, pose.peekMode);
    gl.uniform1i(u.hat, hat);
    gl.uniform1i(u.glasses, glasses);
    gl.uniform1i(u.neck, neck);
    gl.uniform1i(u.clothes, clothes);
    gl.uniform1i(u.socks, socks);
    if (needOutfits) {
      const cd = this.stepCloth(state, heading, this.lastDt);
      gl.uniform4f(u.clothDyn, cd.wind, cd.sway, cd.lift, cd.wavePhase);
    }

    gl.uniform3fv(u.rump, pose.rump);
    gl.uniform3fv(u.mid, pose.mid);
    gl.uniform3fv(u.chest, pose.chest);
    gl.uniform3fv(u.radii, pose.radii);
    gl.uniform3fv(u.head, pose.head);
    gl.uniform3fv(u.headRadii, coat.headRadii);
    gl.uniform1f(u.earScale, coat.earScale);
    gl.uniform1f(u.tailScale, coat.tailScale);
    gl.uniformMatrix3fv(u.headInvRot, false, rotMatYawPitchRoll(pose.headYaw, pose.headPitch, pose.headRoll));
    gl.uniform1f(u.earFold, pose.earFold);

    for (let i = 0; i < 3; i++) {
      gl.uniform3fv(u.legFL[i], pose.legs.fl[i]);
      gl.uniform3fv(u.legFR[i], pose.legs.fr[i]);
      gl.uniform3fv(u.legBL[i], pose.legs.bl[i]);
      gl.uniform3fv(u.legBR[i], pose.legs.br[i]);
    }
    gl.uniform4fv(u.legRadii, pose.legRadii);
    const tailPts = sampleCatmullRom(pose.tail, 9);
    for (let i = 0; i < 9; i++) {
      gl.uniform3fv(u.tail[i], tailPts[i]);
    }
    gl.uniform2fv(u.shadowInfo, pose.shadowInfo);

    gl.uniform3fv(u.coatBody, coat.body);
    gl.uniform3fv(u.coatShade, coat.shade);
    gl.uniform3fv(u.coatCrease, coat.crease);
    gl.uniform3fv(u.coatEarInner, coat.earInner);
    const eyePreset = state.eyeColor && state.eyeColor !== 'auto' ? EYE_COLORS[state.eyeColor] : null;
    const eyeL = eyePreset ? eyePreset.l : coat.eye;
    const eyeR = eyePreset ? eyePreset.r : coat.eye;
    gl.uniform3fv(u.coatEye, eyeL);
    gl.uniform3fv(u.coatEyeR, eyeR);
    gl.uniform2f(u.eyeLook, gaze.eyeX, gaze.eyeY);
    gl.uniform1f(u.glowRim, state.glowRim ? 1.0 : 0.0);
    gl.uniform3fv(u.coatPupil, coat.pupil);
    gl.uniform3fv(u.coatNose, coat.nose);
    gl.uniform3fv(u.coatMouth, coat.mouth);
    gl.uniform3fv(u.coatBelly, coat.belly);
    gl.uniform3fv(u.coatSocks, coat.socks);
    gl.uniform3fv(u.coatStripes, coat.stripes);
    gl.uniform1f(u.isDark, coat.isDark);
    gl.uniform1i(u.styleFlag, coat.styleFlag);

    gl.drawArrays(gl.TRIANGLES, 0, 3);

    this.ctx.setTransform(1, 0, 0, 1, 0, 0);
    this.ctx.clearRect(0, 0, this.w, this.h);
    this.ctx.drawImage(this.glCanvas, 0, 0);
    this.drawOverlays(this.ctx, state, heading, pose);

    return {
      renderer: 'sdf',
      view: 'sdf-3d',
      clip: state.action || 'idle',
      coat: state.coat || 'black',
      hat: hat === 1 ? 'a' : hat === 2 ? 'b' : 'none',
      glasses: glasses === 1 ? 'a' : glasses === 2 ? 'b' : 'none',
      neck: neck === 1 ? 'a' : neck === 2 ? 'b' : 'none',
      clothes: clothes === 1 ? 'a' : clothes === 2 ? 'b' : 'none',
      socks: socks === 1 ? 'a' : socks === 2 ? 'b' : 'none',
      slots: 1,
      source: 'sdf',
    };
  }
}
