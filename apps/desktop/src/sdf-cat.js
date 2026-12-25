// Clean-room WebGL2 3D Smooth-Min SDF Raymarched Cat Renderer.
// Local cat space: +X forward (nose), +Y right (cat's right side), +Z up (ground z = 0).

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
  },
  white: {
    body: [0.96, 0.95, 0.92],
    shade: [0.86, 0.83, 0.79],
    crease: [0.68, 0.65, 0.62],
    earInner: [0.95, 0.68, 0.72],
    eye: [0.32, 0.64, 0.92],
    pupil: [0.05, 0.11, 0.18],
    nose: [0.92, 0.59, 0.64],
    mouth: [0.88, 0.46, 0.52],
    belly: [1.0, 1.0, 1.0],
    socks: [0.96, 0.95, 0.92],
    stripes: [0.96, 0.95, 0.92],
    isDark: 0.0,
    styleFlag: 0,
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
  },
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

const FRAG_SRC = `#version 300 es
precision highp float;

out vec4 fragColor;

uniform vec2 uRes;
uniform int uZero;
uniform float uHeading;
uniform float uPhase;
uniform int uEyeMode;       // 0=open, 1=blink, 2=happy, 3=sleep, 4=dizzy
uniform float uMouthOpen;
uniform float uShowSpinner;
uniform int uCurledBall;
uniform float uBallSpin;
uniform int uPeekMode;
uniform int uHat;           // 0=none, 1=beret, 2=glasses
uniform int uNeck;          // 0=none, 1=bowtie, 2=scarf

uniform vec3 uRump;
uniform vec3 uMid;
uniform vec3 uChest;
uniform vec3 uRadii;        // rump, mid, chest radii
uniform vec3 uHead;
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

vec3 toLocal(vec3 wp) {
  float ch = cos(-uHeading);
  float sh = sin(-uHeading);
  return vec3(wp.x * ch - wp.y * sh, wp.x * sh + wp.y * ch, wp.z);
}

struct Hit {
  float d;
  float mat;       // 0=cat, 1=beret, 2=glasses, 3=bowtie, 4=scarf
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
      float r0 = mix(0.049, 0.036, pow(t0, 0.85));
      float r1 = mix(0.049, 0.036, pow(t1, 0.85));
      dTail = min(dTail, sdRoundCone(p, uTail[i], uTail[i + 1], r0, r1));
    }
  }

  // Head + plump 3D conical-rounded ears
  vec3 hp = uHeadInvRot * (p - uHead);
  float dHead = sdEllipsoid(hp, vec3(0.242, 0.272, 0.232));
  float ed = uEarFold * 0.06;
  float earL = sdRoundCone(
    hp,
    vec3(-0.01, -0.142, 0.12 - ed * 0.4),
    vec3(0.015, -0.205, 0.385 - ed),
    0.095,
    0.020
  );
  float earR = sdRoundCone(
    hp,
    vec3(-0.01,  0.142, 0.12 - ed * 0.4),
    vec3(0.015,  0.205, 0.385 - ed),
    0.095,
    0.020
  );
  float dEars = min(earL, earR);
  float dHeadFull = smin(dHead, dEars, 0.036);

  float dCat;
  if (uPeekMode == 1) {
    // Clip lower body cleanly along the window ledge plane so only head, ears & front paws peek over.
    dBody = max(dBody, -(p.z - 0.02));
    dCat = smin(dBody, dLegs, 0.030);
    dCat = smin(dCat, dHeadFull, 0.038);
  } else {
    dCat = smin(dBody, dLegs, 0.036);
    dCat = smin(dCat, dTail, 0.036);
    dCat = smin(dCat, dHeadFull, 0.042);
  }

  h.d = dCat;
  h.dBody = dBody;
  h.dHead = dHeadFull;
  h.dLegs = dLegs;
  h.dEars = dEars;
  h.dTail = dTail;

  // Outfits tracked in 3D space
  if (uHat == 1) {
    vec3 bp = hp - vec3(0.0, 0.02, 0.22);
    float beret = sdEllipsoid(bp, vec3(0.18, 0.20, 0.062));
    float nub = sdSphere(bp - vec3(0.0, 0.0, 0.068), 0.022);
    float dBeret = smin(beret, nub, 0.015);
    if (dBeret < h.d) { h.d = dBeret; h.mat = 1.0; }
  } else if (uHat == 2) {
    float gL = sdTorus(hp - vec3(0.228, -0.112, 0.015), vec2(0.088, 0.011));
    float gR = sdTorus(hp - vec3(0.228,  0.112, 0.015), vec2(0.088, 0.011));
    float bridge = sdRoundCone(hp, vec3(0.242, -0.028, 0.015), vec3(0.242, 0.028, 0.015), 0.010, 0.010);
    float dG = min(min(gL, gR), bridge);
    if (dG < h.d) { h.d = dG; h.mat = 2.0; }
  }

  if (uNeck == 1) {
    vec3 np = p - (uChest + vec3(0.165, 0.0, 0.095));
    float wL = sdRoundCone(np, vec3(0.0, 0.0, 0.0), vec3(0.01, -0.115, 0.015), 0.024, 0.052);
    float wR = sdRoundCone(np, vec3(0.0, 0.0, 0.0), vec3(0.01,  0.115, 0.015), 0.024, 0.052);
    float knot = sdSphere(np, 0.032);
    float dBow = min(min(wL, wR), knot);
    if (dBow < h.d) { h.d = dBow; h.mat = 3.0; }
  } else if (uNeck == 2) {
    vec3 sp = p - (uChest + vec3(0.04, 0.0, 0.105));
    vec3 tilt = vec3(sp.z * 0.96 - sp.x * 0.28, sp.y, sp.x * 0.96 + sp.z * 0.28);
    float collar = sdTorus(tilt, vec2(0.155, 0.038));
    float tail = sdRoundCone(sp, vec3(0.145, 0.06, -0.01), vec3(0.165, 0.095, -0.145), 0.034, 0.028);
    float dScarf = smin(collar, tail, 0.02);
    if (dScarf < h.d) { h.d = dScarf; h.mat = 4.0; }
  }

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
  if (h.mat > 0.5) {
    float ndl = clamp(dot(n, normalize(vec3(0.45, 0.65, 0.72))), 0.0, 1.0);
    float cel = smoothstep(0.15, 0.45, ndl);
    if (h.mat < 1.5) return mix(vec3(0.56, 0.14, 0.23), vec3(0.82, 0.27, 0.38), cel); // beret
    if (h.mat < 2.5) return mix(vec3(0.76, 0.56, 0.18), vec3(0.98, 0.82, 0.38), cel); // gold glasses
    if (h.mat < 3.5) return mix(vec3(0.74, 0.27, 0.40), vec3(0.94, 0.46, 0.58), cel); // bowtie
    return mix(vec3(0.24, 0.52, 0.78), vec3(0.42, 0.72, 0.96), cel);                  // scarf
  }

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
    // Orange tabby: soft cream belly + tiger stripes
    if (p.z < uMid.z - 0.04 && h.dBody < 0.04) col = mix(col, uCoatBelly, 0.85);
    float stripeWave = sin(p.x * 26.0 + p.z * 8.0);
    float topMask = smoothstep(-0.05, 0.18, p.z - uMid.z + 0.08);
    if (stripeWave > 0.55 && topMask > 0.2 && h.dBody < 0.03) col = uCoatStripes;
    if (h.dTail < 0.025 && sin(length(p - uTail[0]) * 38.0) > 0.35) col = uCoatStripes;
    if (hp.x > 0.05 && hp.z > 0.10 && abs(hp.y) < 0.12) {
      float fh = sin(hp.y * 55.0);
      if (fh > 0.42) col = uCoatStripes;
    }
    if (h.minLegZ < 0.075 && h.dLegs < 0.03) col = uCoatSocks;
  } else if (uStyleFlag == 2 && uCurledBall == 0) {
    // Tuxedo: white chest bib + white socks
    if (hp.x < 0.2 && p.x > uChest.x + 0.04 && abs(p.y) < 0.11 && p.z < uChest.z + 0.08 && h.dBody < 0.04) {
      col = uCoatBelly;
    }
    if (h.minLegZ < 0.085 && h.dLegs < 0.03) col = uCoatSocks;
  } else if (uStyleFlag == 3 && uCurledBall == 0) {
    // Calico: warm orange & charcoal patches
    vec3 orangePatch = vec3(0.90, 0.51, 0.20);
    vec3 darkPatch = vec3(0.11, 0.10, 0.12);
    if (length(hp - vec3(0.06, -0.17, 0.12)) < 0.19) col = orangePatch;
    if (length(hp - vec3(0.05,  0.19, 0.11)) < 0.16) col = darkPatch;
    if (length(p - (uRump + vec3(-0.02, 0.08, 0.10))) < 0.16) col = darkPatch;
    if (length(p - uTail[8]) < 0.11) col = orangePatch;
  }

  // Subtle crisp ink-line creases (classic Dotkin / Cat Cursor readability on matte black fur!)
  if (uCurledBall == 0) {
    float neckCrease = abs(h.dBody - h.dHead);
    float legCrease = abs(h.dBody - h.dLegs);
    float earCrease = abs(h.dHead - h.dEars);
    float graze = 1.0 - abs(dot(n, -rd));
    if (neckCrease < 0.011 && p.z > uChest.z - 0.02 && hp.x < 0.18 && uIsDark > 0.5) {
      col = mix(col, uCoatCrease, 0.72 * smoothstep(0.011, 0.002, neckCrease));
    }
    if (legCrease < 0.010 && h.dLegs < 0.03 && uIsDark > 0.5) {
      col = mix(col, uCoatCrease, 0.55 * smoothstep(0.010, 0.002, legCrease) * smoothstep(0.35, 0.75, graze));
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

  // Subtle warm inner ear shading on front-facing ears
  if (h.dEars < 0.028 && hp.x > -0.01 && hp.z > 0.15 && abs(hp.y) > 0.11) {
    vec2 earPos = vec2(abs(hp.y) - 0.175, hp.z - 0.24);
    float tri = max(abs(earPos.x) * 2.1 + earPos.y * 0.9, -earPos.y * 1.15);
    if (tri < 0.068) {
      col = mix(col, uCoatEarInner, smoothstep(0.068, 0.052, tri) * 0.85);
    }
  }

  // Facial features strictly on the front hemisphere of the head (hp.x > 0.06), or peeking during roll ball.
  float eyeGate = uCurledBall == 1 ? -0.14 : 0.06;
  if (hp.x > eyeGate) {
    float sideY = abs(hp.y) - 0.106;
    float ez = hp.z - 0.005;
    vec2 ep = vec2(sideY, ez);

    if (uEyeMode == 0) {
      // Iconic bold golden-ring eye with large dark pupil + tiny glint
      float outerR = length(ep / vec2(0.068, 0.080));
      float innerR = length(ep / vec2(0.043, 0.052));
      float eyeMask = 1.0 - smoothstep(0.90, 1.04, outerR);
      float pupilMask = 1.0 - smoothstep(0.86, 1.05, innerR);
      col = mix(col, uCoatEye, eyeMask);
      col = mix(col, uCoatPupil, pupilMask);
      float glint = length((ep - vec2(-0.015, 0.020)) / vec2(0.013, 0.015));
      col = mix(col, vec3(1.0), 1.0 - smoothstep(0.7, 1.1, glint));
    } else if (uEyeMode == 1) {
      // Closed blink arc
      float arc = abs(ez + 0.012 - ep.x * ep.x * 1.2);
      if (abs(ep.x) < 0.055 && arc < 0.014) {
        col = mix(col, uCoatEye, 1.0 - smoothstep(0.009, 0.014, arc));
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
    }

    // Tiny subtle nose for non-black coats
    if (uIsDark < 0.5 && uMouthOpen < 0.5 && hp.x > 0.17) {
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
  float haloA = (1.0 - smoothstep(borderW, borderW + px * 2.4, minDist)) * 0.16;
  if (haloA > 0.001) {
    vec3 haloPre = vec3(0.10, 0.09, 0.12) * haloA;
    outCol = haloPre + outCol * (1.0 - haloA);
    outA = haloA + outA * (1.0 - haloA);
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

function rotMatPitchRoll(pitch, roll) {
  // Returns inverse rotation matrix (transpose of R_y(-pitch) * R_x(roll)) in column-major order for GLSL.
  // Local head space: +X nose, +Y right, +Z up.
  // Positive pitch tilts nose UP (+Z). Positive roll tilts right ear DOWN.
  const cp = Math.cos(pitch);
  const sp = Math.sin(pitch);
  const cr = Math.cos(roll);
  const sr = Math.sin(roll);
  // Forward = R_pitch * R_roll:
  // row 0: [cp, 0, -sp] -> actually nose tilts up means +X -> +Z so (x,z) -> (x*cp - z*sp, x*sp + z*cp)
  const r00 = cp;
  const r01 = -sp * sr;
  const r02 = -sp * cr;
  const r10 = 0;
  const r11 = cr;
  const r12 = -sr;
  const r20 = sp;
  const r21 = cp * sr;
  const r22 = cp * cr;
  // Transpose (inverse) in column-major layout for WebGL uniformMatrix3fv:
  return new Float32Array([r00, r01, r02, r10, r11, r12, r20, r21, r22]);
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
      const vs = compileShader(gl, gl.VERTEX_SHADER, VERT_SRC);
      const fs = compileShader(gl, gl.FRAGMENT_SHADER, FRAG_SRC);
      const prog = gl.createProgram();
      gl.attachShader(prog, vs);
      gl.attachShader(prog, fs);
      gl.linkProgram(prog);
      if (!gl.getProgramParameter(prog, gl.LINK_STATUS)) {
        throw new Error(`Program link failed: ${gl.getProgramInfoLog(prog)}`);
      }
      gl.useProgram(prog);
      this.prog = prog;

      const buf = gl.createBuffer();
      gl.bindBuffer(gl.ARRAY_BUFFER, buf);
      gl.bufferData(
        gl.ARRAY_BUFFER,
        new Float32Array([-1, -1, 3, -1, -1, 3]),
        gl.STATIC_DRAW,
      );
      const loc = gl.getAttribLocation(prog, 'aPos');
      gl.enableVertexAttribArray(loc);
      gl.vertexAttribPointer(loc, 2, gl.FLOAT, false, 0, 0);

      const u = (name) => gl.getUniformLocation(prog, name);
      this.u = {
        res: u('uRes'),
        zero: u('uZero'),
        heading: u('uHeading'),
        phase: u('uPhase'),
        eyeMode: u('uEyeMode'),
        mouthOpen: u('uMouthOpen'),
        showSpinner: u('uShowSpinner'),
        curledBall: u('uCurledBall'),
        ballSpin: u('uBallSpin'),
        peekMode: u('uPeekMode'),
        hat: u('uHat'),
        neck: u('uNeck'),
        rump: u('uRump'),
        mid: u('uMid'),
        chest: u('uChest'),
        radii: u('uRadii'),
        head: u('uHead'),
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
        coatPupil: u('uCoatPupil'),
        coatNose: u('uCoatNose'),
        coatMouth: u('uCoatMouth'),
        coatBelly: u('uCoatBelly'),
        coatSocks: u('uCoatSocks'),
        coatStripes: u('uCoatStripes'),
        isDark: u('uIsDark'),
        styleFlag: u('uStyleFlag'),
      };
      this.ready = true;
    } catch (err) {
      console.error('SdfCat init failed:', err);
    }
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

  buildPose(state) {
    const action = state.action || 'idle';
    const phase = Number.isFinite(state.phase) ? clamp(state.phase, 0, 0.9999) : 0;
    const p = phase * Math.PI * 2;
    const rollDir = state.rollDir < 0 ? -1 : 1;

    // Default neutral standing pose (meters-ish toy scale, z = 0 ground).
    let rump = [-0.21, 0.0, 0.29];
    let mid = [0.0, 0.0, 0.30];
    let chest = [0.18, 0.0, 0.32];
    let radii = [0.16, 0.155, 0.155];
    let head = [0.24, 0.0, 0.53];
    let headPitch = 0.0;
    let headRoll = 0.0;
    let earFold = 0.0;
    let eyeMode = 0;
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
      if (phase > 0.76 && phase < 0.84) eyeMode = 1;
    } else if (action === 'walk') {
      const bounce = Math.abs(Math.sin(p * 2.0)) * 0.032;
      rump[2] += bounce;
      mid[2] += bounce;
      chest[2] += bounce;
      head[2] += bounce + Math.sin(p * 2.0) * 0.012;
      headRoll = Math.sin(p) * 0.06;

      const stride = (leg, ph, bx, sy, hz, isBack) => {
        const s = Math.sin(ph);
        const c = Math.max(0, Math.cos(ph));
        const reach = isBack ? 0.145 : 0.155;
        const lift = c * 0.115;
        leg[0] = [bx, sy * 0.92, hz + bounce * 0.6];
        leg[1] = [bx + s * reach * 0.50 + (isBack ? -0.03 : 0.028), sy, 0.155 + lift * 0.7];
        leg[2] = [bx + s * reach, sy, 0.055 + lift];
      };
      stride(legs.fl, p, 0.16, -0.10, 0.29, false);
      stride(legs.br, p, -0.17, 0.105, 0.28, true);
      stride(legs.fr, p + Math.PI, 0.16, 0.10, 0.29, false);
      stride(legs.bl, p + Math.PI, -0.17, -0.105, 0.28, true);

      tail = [
        [-0.29, 0.0, 0.31 + bounce],
        [-0.42, Math.sin(p - 0.5) * 0.03, 0.36 + bounce * 0.8],
        [-0.53, Math.sin(p - 1.1) * 0.06, 0.48 + bounce * 0.5],
        [-0.55, Math.sin(p - 1.7) * 0.09, 0.62 + Math.sin(p - 1.0) * 0.02],
        [-0.45, Math.sin(p - 2.3) * 0.11, 0.72 + Math.sin(p - 1.5) * 0.025],
      ];
    } else if (action === 'run') {
      const wave = Math.sin(p);
      const liftBody = Math.max(0, wave) * 0.11;
      rump[2] = 0.29 + liftBody - wave * 0.03;
      mid[2] = 0.31 + liftBody;
      chest[2] = 0.32 + liftBody + wave * 0.03;
      head = [0.27, 0.0, 0.51 + liftBody + wave * 0.04];
      headPitch = -0.12;
      earFold = 0.24;
      shadowInfo = [0.66, 0.36];

      const fReach = Math.sin(p + 0.5) * 0.19;
      const fLift = Math.max(0, Math.cos(p + 0.5)) * 0.145;
      const bReach = -Math.sin(p) * 0.19;
      const bLift = Math.max(0, Math.cos(p)) * 0.145;

      legs.fl = [[0.17, -0.095, chest[2] - 0.02], [0.18 + fReach * 0.55, -0.10, 0.165 + fLift * 0.6], [0.18 + fReach, -0.10, 0.055 + fLift]];
      legs.fr = [[0.17,  0.095, chest[2] - 0.02], [0.18 + fReach * 0.40,  0.10, 0.165 + fLift * 0.5], [0.15 + fReach,  0.10, 0.055 + Math.max(0, fLift - 0.02)]];
      legs.bl = [[-0.17, -0.105, rump[2] - 0.02], [-0.19 + bReach * 0.40, -0.11, 0.155 + bLift * 0.5], [-0.17 + bReach, -0.105, 0.055 + bLift]];
      legs.br = [[-0.17,  0.105, rump[2] - 0.02], [-0.19 + bReach * 0.35,  0.11, 0.155 + bLift * 0.4], [-0.14 + bReach,  0.105, 0.055 + Math.max(0, bLift - 0.02)]];

      tail = [
        [-0.29, 0.01, rump[2] + 0.02],
        [-0.43, Math.sin(p - 0.5) * 0.035, rump[2] + 0.04 + Math.sin(p - 0.6) * 0.018],
        [-0.56, Math.sin(p - 1.1) * 0.068, rump[2] + 0.09 + Math.sin(p - 1.2) * 0.035],
        [-0.65, Math.sin(p - 1.7) * 0.095, rump[2] + 0.16 + Math.sin(p - 1.8) * 0.048],
        [-0.69, Math.sin(p - 2.3) * 0.115, rump[2] + 0.23 + Math.sin(p - 2.3) * 0.055],
      ];
    } else if (action === 'sit' || action === 'load') {
      rump = [-0.13, 0.0, 0.18];
      mid = [-0.02, 0.0, 0.27];
      chest = [0.10, 0.0, 0.38];
      radii = [0.19, 0.17, 0.155];
      head = [0.13, 0.0, 0.57];
      legs.fl = [[0.10, -0.09, 0.33], [0.16, -0.095, 0.18], [0.18, -0.085, 0.055]];
      legs.fr = [[0.10,  0.09, 0.33], [0.16,  0.095, 0.18], [0.18,  0.085, 0.055]];
      legs.bl = [[-0.14, -0.12, 0.16], [-0.08, -0.15, 0.10], [0.02, -0.14, 0.055]];
      legs.br = [[-0.14,  0.12, 0.16], [-0.08,  0.15, 0.10], [0.02,  0.14, 0.055]];
      tail = [
        [-0.22, 0.06, 0.12],
        [-0.28, 0.21, 0.08],
        [-0.18, 0.30, 0.06],
        [-0.02, 0.29 + Math.sin(p - 0.8) * 0.032, 0.058],
        [0.12, 0.23 + Math.sin(p - 1.5) * 0.052, 0.06],
      ];
      if (action === 'sit' && phase > 0.76 && phase < 0.85) eyeMode = 1;
      if (action === 'load') showSpinner = 1.0;
    } else if (action === 'left' || action === 'right' || action === 'both') {
      const punch = Math.sin(Math.min(1, phase * 1.45) * Math.PI);
      rump = [-0.21, 0.0, 0.26];
      mid = [-0.02, 0.0, 0.30 + punch * 0.03];
      chest = [0.16, 0.0, 0.35 + punch * 0.05];
      head = [0.21, 0.0, 0.56 + punch * 0.03];
      headRoll = (action === 'left' ? -1 : action === 'right' ? 1 : 0) * punch * 0.12;

      const reach = (leg, sideY, spread) => {
        const targetY = action === 'both' ? sideY + spread : sideY * 0.42;
        leg[0] = [0.15, sideY * 0.9, 0.34 + punch * 0.04];
        leg[1] = [0.30 + punch * 0.09, sideY * 0.72 + targetY * 0.28, 0.26 + punch * 0.04];
        leg[2] = [0.44 + punch * 0.14, targetY, 0.11 + punch * 0.06];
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
      legs.fl = [[0.19, -0.09, 0.18], [0.35, -0.092, 0.09], [0.49, -0.085, 0.058]];
      legs.fr = [[0.19,  0.09, 0.18], [0.35,  0.092, 0.09], [0.49,  0.085, 0.058]];
      const hindStride = (leg, ph, sy) => {
        const s = Math.sin(ph) * amp;
        const lift = Math.max(0, Math.cos(ph)) * amp * 0.115;
        const reach = 0.15;
        leg[0] = [-0.22, sy * 0.96, 0.34 + bounce * 0.6];
        leg[1] = [-0.24 + s * reach * 0.45, sy * 1.05, 0.18 + lift * 0.65];
        leg[2] = [-0.22 + s * reach, sy, 0.055 + lift];
      };
      hindStride(legs.bl, p, -0.11);
      hindStride(legs.br, p + Math.PI, 0.11);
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
      head = [0.0, 0.0, 0.30];
      shadowInfo = [0.46, 0.34];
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
      const sway = Math.sin(p * 2.0);
      rump = [-0.12, sway * 0.018, 0.19];
      mid = [0.0, sway * 0.028, 0.28];
      chest = [0.11, sway * 0.036, 0.37];
      radii = [0.185, 0.165, 0.155];
      head = [0.14, sway * 0.042, 0.56];
      headRoll = sway * 0.14;
      eyeMode = 2;
      legs.fl = [[0.11, -0.09, 0.32], [0.16, -0.09, 0.18], [0.17, -0.085, 0.055]];
      legs.fr = [[0.11,  0.09, 0.32], [0.16,  0.09, 0.18], [0.17,  0.085, 0.055]];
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
      const wig = Math.sin(p * 3.0);
      rump = [-0.18, 0.0, 0.16];
      mid = [0.0, 0.0, 0.15];
      chest = [0.17, 0.0, 0.16];
      radii = [0.16, 0.165, 0.155];
      head = [0.31, 0.05, 0.20];
      headRoll = 0.22 + wig * 0.08;
      earFold = 0.24;
      eyeMode = 4;
      shadowInfo = [0.76, 0.40];
      legs.fl = [[0.15, -0.11, 0.18], [0.21, -0.14 + wig * 0.02, 0.31], [0.24, -0.13 + wig * 0.04, 0.43]];
      legs.fr = [[0.15,  0.11, 0.18], [0.12,  0.14 - wig * 0.02, 0.32], [0.09,  0.13 - wig * 0.04, 0.44]];
      legs.bl = [[-0.16, -0.11, 0.18], [-0.22, -0.14 - wig * 0.02, 0.31], [-0.24, -0.13 - wig * 0.04, 0.42]];
      legs.br = [[-0.16,  0.11, 0.18], [-0.12,  0.14 + wig * 0.02, 0.32], [-0.09,  0.13 + wig * 0.04, 0.43]];
      tail = [
        [-0.29, 0.01, 0.12],
        [-0.43, 0.10, 0.08],
        [-0.56, 0.15, 0.075],
        [-0.67, 0.11, 0.085],
        [-0.73, 0.04, 0.10],
      ];
    } else if (action === 'sleep' || action === 'lie') {
      const br = Math.sin(p) * 0.018;
      rump = [-0.14, -0.07, 0.14 + br * 0.4];
      mid = [0.0, -0.01, 0.15 + br * 0.6];
      chest = [0.13, 0.05, 0.14 + br * 0.4];
      radii = [0.185, 0.18, 0.16];
      head = [0.18, 0.14, 0.21 + br * 0.3];
      headPitch = -0.12;
      headRoll = 0.22;
      earFold = 0.18;
      eyeMode = action === 'sleep' ? 3 : 1;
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
    } else if (action === 'peek') {
      peekMode = 1;
      rump = [-0.15, 0.0, -0.02];
      mid = [-0.10, 0.0, 0.02];
      chest = [-0.04, 0.0, 0.06];
      radii = [0.135, 0.145, 0.155];
      head = [0.04, 0.0, 0.23 + Math.sin(p) * 0.012];
      headPitch = 0.05 + Math.sin(p) * 0.03;
      headRoll = Math.sin(p) * 0.08;
      if (phase > 0.78 && phase < 0.85) eyeMode = 1;
      legs.fl = [[0.02, -0.14, 0.04], [0.13, -0.16, 0.045], [0.22, -0.155, 0.038]];
      legs.fr = [[0.02,  0.14, 0.04], [0.13,  0.16, 0.045], [0.22,  0.155, 0.038]];
      legRadii[0] = 0.058;
      legRadii[1] = 0.058;
      legRadii[2] = 0.001;
      legRadii[3] = 0.001;
    }

    return {
      rump, mid, chest, radii, head, headPitch, headRoll, earFold,
      eyeMode, mouthOpen, showSpinner, curledBall, ballSpin, peekMode, shadowInfo,
      legs, legRadii, tail,
    };
  }

  drawOverlays(c, state, heading, pose) {
    const action = state.action || 'idle';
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
      headPitch: p.headPitch,
      headRoll: p.headRoll,
      earFold: p.earFold,
      eyeMode: p.eyeMode,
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

  blendPose(target, state) {
    const now = typeof performance !== 'undefined' ? performance.now() : Date.now();
    const dt = this.lastTime > 0 ? clamp((now - this.lastTime) / 1000, 0.001, 0.05) : 0.016;
    this.lastTime = now;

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
    const rate = ['left', 'right', 'both', 'meow'].includes(action)
      ? 26
      : action === 'stretch'
        ? 18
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
    cur.headPitch += (target.headPitch - cur.headPitch) * f;
    cur.headRoll += (target.headRoll - cur.headRoll) * f;
    cur.earFold += (target.earFold - cur.earFold) * f;
    lerpArr(cur.shadowInfo, target.shadowInfo);
    lerpArr(cur.legRadii, target.legRadii);
    for (const k of ['fl', 'fr', 'bl', 'br']) {
      for (let i = 0; i < 3; i++) lerpArr(cur.legs[k][i], target.legs[k][i]);
    }
    for (let i = 0; i < 5; i++) lerpArr(cur.tail[i], target.tail[i]);

    cur.eyeMode = target.eyeMode;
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
    const u = this.u;
    const coat = COATS[state.coat] || COATS.black;
    const hat = state.hat === 'a' ? 1 : state.hat === 'b' ? 2 : 0;
    const neck = state.neck === 'a' ? 1 : state.neck === 'b' ? 2 : 0;
    const heading = Number.isFinite(state.heading)
      ? state.heading
      : DIR8_TO_HEADING[Math.max(0, Math.min(7, Number(state.direction) || 6))];
    const pose = this.blendPose(this.buildPose(state), state);

    gl.viewport(0, 0, this.w, this.h);
    gl.clearColor(0, 0, 0, 0);
    gl.clear(gl.COLOR_BUFFER_BIT);
    gl.useProgram(this.prog);

    gl.uniform2f(u.res, this.w, this.h);
    gl.uniform1i(u.zero, 0);
    gl.uniform1f(u.heading, heading);
    gl.uniform1f(u.phase, Number.isFinite(state.phase) ? clamp(state.phase, 0, 0.9999) : 0);
    gl.uniform1i(u.eyeMode, pose.eyeMode);
    gl.uniform1f(u.mouthOpen, pose.mouthOpen);
    gl.uniform1f(u.showSpinner, pose.showSpinner);
    gl.uniform1i(u.curledBall, pose.curledBall);
    gl.uniform1f(u.ballSpin, pose.ballSpin);
    gl.uniform1i(u.peekMode, pose.peekMode);
    gl.uniform1i(u.hat, hat);
    gl.uniform1i(u.neck, neck);

    gl.uniform3fv(u.rump, pose.rump);
    gl.uniform3fv(u.mid, pose.mid);
    gl.uniform3fv(u.chest, pose.chest);
    gl.uniform3fv(u.radii, pose.radii);
    gl.uniform3fv(u.head, pose.head);
    gl.uniformMatrix3fv(u.headInvRot, false, rotMatPitchRoll(pose.headPitch, pose.headRoll));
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
    gl.uniform3fv(u.coatEye, coat.eye);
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
      neck: neck === 1 ? 'a' : neck === 2 ? 'b' : 'none',
      slots: 1,
      source: 'sdf',
    };
  }
}
