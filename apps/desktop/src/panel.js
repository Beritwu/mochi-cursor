import './panel.css';
import { invoke, isTauri } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import { SdfCat } from './sdf-cat.js';
import { drawDetailedFish } from './fish-art.js';

const ACTIONS = [
  { id: 'feed', name: '投喂小鱼干', tag: '互动', hint: '长按左键放鱼干：近处扑吃，远处闻味冲吃，吃完舔嘴洗脸', dur: 4400 },
  { id: 'groom', name: '舔毛洗脸', tag: '互动', hint: '发呆坐下片刻也会自动舔毛洗脸；舔湿右爪→绕耳擦脸→再舔再擦，惬意理毛', dur: 2800 },
  { id: 'pounce', name: '激光扑抓', tag: '互动', hint: '切到逗猫激光后长按左键移动，停下时猫咪蹲身猛扑', dur: 650 },
  { id: 'sniff', name: '闻味寻鱼', tag: '互动', hint: '小鱼干放远时，猫咪低头左右闻味沿气味小跑找过去', dur: 1450 },
  { id: 'drool', name: '星星眼流口水', tag: '互动', hint: '闻到小鱼干靠近时双眼变金星、冒口水准备开吃', dur: 1050 },
  { id: 'meow', name: '调音量喵叫', tag: '音量', hint: '按键盘音量键、静音键，或拖动系统音量条', dur: 1250 },
  { id: 'purr', name: '轻晃呼噜', tag: '抚摸', hint: '正常速度左右轻晃鼠标约 4 下，冒爱心', dur: 1400 },
  { id: 'fall', name: '猛晃晕倒', tag: '摇晃', hint: '快速用力左右猛晃鼠标约 4 下，冒星星', dur: 1550 },
  { id: 'roll', name: '滚轮翻滚', tag: '滚轮', hint: '上下滚动鼠标滚轮，团成球前后翻滚', dur: 1200 },
  { id: 'left', name: '左键拍爪', tag: '点击', hint: '单击鼠标左键，前爪向指针位置拍击', dur: 520 },
  { id: 'right', name: '右键拍爪', tag: '点击', hint: '单击鼠标右键，另一只前爪拍击', dur: 520 },
  { id: 'both', name: '中键双拍', tag: '点击', hint: '按下鼠标滚轮中键，双爪齐出', dur: 620 },
  { id: 'stretch', name: '拖拽蹬腿', tag: '拖拽', hint: '按住左键拖文件或拖窗口，后腿随速度蹬地（选文字时自动半透明避让）', dur: 1400 },
  { id: 'walk', name: '跟随走路', tag: '移动', hint: '正常移动鼠标，猫咪跟在指针身后小步走', dur: 1300 },
  { id: 'run', name: '快速奔跑', tag: '移动', hint: '快速甩动鼠标，跃步冲刺追赶', dur: 1000 },
  { id: 'load', name: '加载转圈', tag: '系统', hint: '系统出现等待光标时自动亮起额头进度点', dur: 1600 },
  { id: 'sit', name: '原地坐下', tag: '休息', hint: '鼠标静止超过 4.5 秒后乖乖坐下', dur: 1400 },
  { id: 'lie', name: '趴下小憩', tag: '休息', hint: '休息过渡状态，蜷起四肢放松', dur: 1400 },
  { id: 'sleep', name: '打盹睡觉', tag: '休息', hint: '鼠标静止超过 14 秒后闭眼冒 zZ', dur: 2000 },
  { id: 'wake', name: '伸懒腰醒来', tag: '唤醒', hint: '睡觉时移动鼠标，弓背打哈欠起身', dur: 850 },
  { id: 'idle', name: '站立眨眼', tag: '默认', hint: '停下片刻面向屏幕，偶尔眨眼', dur: 1400 },
];

const COAT_LIST = [
  { id: 'black', label: '纯黑猫', trait: '灵巧修长', swatch: '#1c1a20' },
  { id: 'orange', label: '橘猫', trait: '圆胖短腿', swatch: 'linear-gradient(135deg, #e88e3d 55%, #b85618)' },
  { id: 'tuxedo', label: '奶牛猫', trait: '活泼花斑', swatch: 'linear-gradient(135deg, #1b1b22 52%, #f8f7f3 53%)' },
  { id: 'white', label: '雪白猫', trait: '柔软清秀', swatch: '#f6f4ef' },
  { id: 'calico', label: '三花猫', trait: '小巧傲娇', swatch: 'conic-gradient(#f8f4ec 0 180deg, #e27e2f 180deg 280deg, #1e1c22 280deg)' },
];

const EXPRESSION_LIST = [
  { id: 'auto', label: '跟随动作' },
  { id: 'neutral', label: '自然' },
  { id: 'happy', label: '开心' },
  { id: 'curious', label: '好奇' },
  { id: 'smug', label: '得意' },
  { id: 'confused', label: '疑惑' },
  { id: 'angry', label: '生气' },
  { id: 'scared', label: '害怕' },
  { id: 'surprised', label: '惊讶' },
  { id: 'sleepy', label: '困倦' },
  { id: 'cuddly', label: '撒娇' },
];

const EYE_COLOR_LIST = [
  { id: 'auto', label: '跟随品种' },
  { id: 'gold', label: '琥珀金' },
  { id: 'green', label: '翡翠绿' },
  { id: 'blue', label: '晴空蓝' },
  { id: 'pink', label: '樱花粉' },
  { id: 'violet', label: '冰晶紫' },
  { id: 'odd', label: '蓝金异瞳' },
];

const DEFAULT_SETTINGS = {
  visible: true,
  quiet: false,
  park: false,
  typingGhostEnabled: true,
  autostart: false,
  size: 128,
  coat: 'black',
  expr: 'auto',
  hat: 'none',
  glasses: 'none',
  neck: 'none',
  clothes: 'none',
  socks: 'none',
  idlePace: 'normal',
  followDistance: 'normal',
  laserDot: 'red',
  activeToy: 'none',
  eyeColor: 'auto',
  glowRim: false,
  sfxMeow: true,
  sfxClick: true,
  sfxMood: true,
  sfxMotion: true,
  volume: 85,
};

function sanitizeLocal(raw) {
  const s = { ...DEFAULT_SETTINGS, ...(raw || {}) };
  s.size = [96, 128, 160].includes(Number(s.size)) ? Number(s.size) : 128;
  s.volume = Math.max(0, Math.min(100, Math.round(Number(s.volume) || 0)));
  if (!['black', 'orange', 'tuxedo', 'white', 'calico'].includes(s.coat)) s.coat = 'black';
  if (!EXPRESSION_LIST.some((e) => e.id === s.expr)) s.expr = 'auto';
  for (const k of ['hat', 'glasses', 'neck', 'clothes', 'socks']) {
    if (!['none', 'a', 'b'].includes(s[k])) s[k] = 'none';
  }
  if (!['fast', 'normal', 'slow'].includes(s.idlePace)) s.idlePace = 'normal';
  if (!['close', 'normal', 'far'].includes(s.followDistance)) s.followDistance = 'normal';
  if (!['none', 'red', 'green', 'amber'].includes(s.laserDot)) s.laserDot = 'red';
  if (!['none', 'laser', 'fish'].includes(s.activeToy)) s.activeToy = 'none';
  if (!EYE_COLOR_LIST.some((e) => e.id === s.eyeColor)) s.eyeColor = 'auto';
  s.glowRim = Boolean(s.glowRim);
  for (const k of ['sfxMeow', 'sfxClick', 'sfxMood', 'sfxMotion']) {
    s[k] = raw && Object.prototype.hasOwnProperty.call(raw, k) ? Boolean(raw[k]) : true;
  }
  return s;
}

function el(tag, attrs = {}, children = []) {
  const node = document.createElement(tag);
  for (const [k, v] of Object.entries(attrs)) {
    if (k === 'className') node.className = v;
    else if (k === 'textContent') node.textContent = v;
    else if (k.startsWith('on') && typeof v === 'function') node.addEventListener(k.slice(2).toLowerCase(), v);
    else if (v !== undefined && v !== null && v !== false) node.setAttribute(k, String(v));
  }
  for (const ch of children) {
    if (ch === null || ch === undefined || ch === false) continue;
    node.appendChild(typeof ch === 'string' ? document.createTextNode(ch) : ch);
  }
  return node;
}

function brandLogo() {
  const wrap = el('div', { className: 'brand-mark' });
  wrap.innerHTML = `<svg width="18" height="18" viewBox="0 0 24 24" fill="none" aria-hidden="true">
    <path d="M5 10L6.5 4L10.5 7.5H13.5L17.5 4L19 10C19.5 14.5 16.5 19 12 19C7.5 19 4.5 14.5 5 10Z" fill="#ffffff"/>
    <circle cx="9.2" cy="12.2" r="2.1" fill="#eab308"/>
    <circle cx="14.8" cy="12.2" r="2.1" fill="#eab308"/>
    <circle cx="9.2" cy="12.2" r="1.0" fill="#16161a"/>
    <circle cx="14.8" cy="12.2" r="1.0" fill="#16161a"/>
  </svg>`;
  return wrap;
}

function yarnIcon() {
  const d = document.createElement('div');
  d.innerHTML = `<svg width="20" height="20" viewBox="0 0 24 24" fill="none" aria-hidden="true">
    <path d="M4.5 12C8 8 16 8 19.5 12M6.5 6.5C11 10 13 14 17.5 17.5M17.5 6.5C13 10 11 14 6.5 17.5" stroke="#16161a" stroke-width="1.8" stroke-linecap="round"/>
  </svg>`;
  return d.firstChild;
}

export async function mountPanel() {
  document.title = 'Popurrs 控制面板';
  const native = isTauri();
  const qs = new URLSearchParams(location.search);
  const initialTab = ['actions', 'looks', 'system'].includes(qs.get('tab')) ? qs.get('tab') : 'actions';
  const initialAction = ACTIONS.some((a) => a.id === qs.get('action')) ? qs.get('action') : 'meow';

  let settings = sanitizeLocal(DEFAULT_SETTINGS);
  let activeTab = initialTab;
  let selectedAction = initialAction;
  let toastTimer = 0;

  if (native) {
    try {
      settings = sanitizeLocal(await invoke('get_settings'));
    } catch (err) {
      console.warn('get_settings failed:', err);
    }
  }

  const root = el('div', { className: 'panel-shell' });
  const toastEl = el('div', { className: 'toast', role: 'status' });
  document.body.innerHTML = '';
  document.body.appendChild(root);
  document.body.appendChild(toastEl);

  function showToast(text) {
    toastEl.textContent = text;
    toastEl.classList.add('show');
    clearTimeout(toastTimer);
    toastTimer = setTimeout(() => toastEl.classList.remove('show'), 1400);
  }

  async function saveSettings(patch, toastText) {
    const next = sanitizeLocal({ ...settings, ...patch });
    settings = next;
    renderHeader();
    renderRightPane();
    if (native) {
      try {
        settings = sanitizeLocal(await invoke('update_settings', { settings: next }));
        renderHeader();
        renderRightPane();
      } catch (err) {
        showToast(`保存失败：${err}`);
        return;
      }
    }
    if (toastText) showToast(toastText);
  }

  // Interactive studio mat state
  const stageCard = el('div', { className: 'stage-card' });
  const stageHintLeft = el('span', { className: 'stage-chip', textContent: '拖动黄色毛线球互动' });
  const stageHintRight = el('span', { className: 'stage-chip', textContent: '点击 / 滚轮试试' });
  stageCard.appendChild(el('div', { className: 'stage-hint' }, [stageHintLeft, stageHintRight]));

  const svgNS = 'http://www.w3.org/2000/svg';
  const stageSvg = document.createElementNS(svgNS, 'svg');
  stageSvg.setAttribute('class', 'stage-svg');
  const yarnLine = document.createElementNS(svgNS, 'path');
  yarnLine.setAttribute('fill', 'none');
  yarnLine.setAttribute('stroke', '#c89e14');
  yarnLine.setAttribute('stroke-width', '2');
  yarnLine.setAttribute('stroke-dasharray', '5 4');
  yarnLine.setAttribute('stroke-linecap', 'round');
  stageSvg.appendChild(yarnLine);
  stageCard.appendChild(stageSvg);

  const previewCanvas = el('canvas', { className: 'stage-canvas', width: 320, height: 320 });
  stageCard.appendChild(previewCanvas);
  const sdf = new SdfCat(previewCanvas);

  const yarnBall = el('div', { className: 'yarn-ball', title: '拖动毛线球逗猫' }, [yarnIcon()]);
  stageCard.appendChild(yarnBall);

  const stageProp = el('canvas', {
    width: 128,
    height: 128,
    style: 'position:absolute;width:64px;height:64px;margin:-32px 0 0 -32px;pointer-events:none;display:none;z-index:5;',
  });
  const stagePropCtx = stageProp.getContext('2d');
  stageCard.appendChild(stageProp);

  const statusTitle = el('div', { className: 'stage-status-title' });
  const statusSub = el('div', { className: 'stage-status-sub' });
  const feedBtn = el('button', {
    className: 'btn-secondary',
    type: 'button',
    textContent: '喂小鱼干',
    onClick: () => triggerPreview('feed', true),
  });
  const meowBtn = el('button', {
    className: 'btn-amber',
    type: 'button',
    textContent: '喵一声',
    onClick: () => triggerPreview('meow'),
  });
  const stageFooter = el('div', { className: 'stage-footer' }, [
    el('div', { className: 'stage-status' }, [statusTitle, statusSub]),
    el('div', { style: 'display:flex;gap:6px;flex-shrink:0' }, [feedBtn, meowBtn]),
  ]);

  const stageCol = el('div', { className: 'stage-col' }, [stageCard, stageFooter]);
  const rightCol = el('div', { className: 'right-col' });
  const topbar = el('header', { className: 'topbar' });
  root.appendChild(topbar);
  root.appendChild(el('main', { className: 'workspace' }, [stageCol, rightCol]));

  // Playground animation physics
  const sim = {
    x: 150,
    y: 205,
    heading: 2.15,
    headHeading: 2.15,
    phase: 0,
    gait: 1,
    rollDir: 1,
    yarnX: 256,
    yarnY: 252,
    yarnDragging: false,
    hoverActive: false,
    hoverX: 150,
    hoverY: 205,
    winPtrActive: false,
    winPtrX: 150,
    winPtrY: 205,
    leftHeld: false,
    fish: null,
    forcedAction: null,
    forcedUntil: 0,
  };

  function updateActionCaption(id) {
    const meta = ACTIONS.find((a) => a.id === id) || ACTIONS[0];
    statusTitle.textContent = meta.name;
    statusSub.textContent = meta.hint;
  }

  function triggerPreview(actionId, syncDesktop = true) {
    const meta = ACTIONS.find((a) => a.id === actionId) || ACTIONS[0];
    selectedAction = meta.id;
    sim.forcedAction = meta.id;
    sim.forcedUntil = performance.now() + meta.dur;
    sim.phase = 0;
    if (['meow', 'purr', 'sit', 'load', 'both'].includes(meta.id)) sim.heading = 1.85;
    if (meta.id === 'walk' || meta.id === 'run' || meta.id === 'stretch') sim.heading = 0.28;
    if (meta.id === 'groom') sim.heading = 1.24;
    if (meta.id === 'feed') sim.heading = 0.94;
    if (meta.id === 'fall') sim.heading = 2.65;
    updateActionCaption(meta.id);
    if (activeTab === 'actions') renderRightPane();
    if (syncDesktop && native) {
      invoke('preview_action', { action: meta.id }).catch((err) => {
        console.warn('preview_action failed:', err);
      });
    }
  }

  // Trigger initial pose cleanly on open (in browser mode do not hide behind idle timer).
  if (!native && qs.has('action')) {
    sim.forcedAction = initialAction;
    sim.forcedUntil = performance.now() + 999999;
    sim.phase = 0.26;
    if (['walk', 'run', 'stretch'].includes(initialAction)) sim.heading = 0.28;
    if (initialAction === 'meow') sim.heading = 2.05;
  }
  updateActionCaption(selectedAction);

  function localPoint(ev) {
    const rect = stageCard.getBoundingClientRect();
    return {
      x: Math.max(24, Math.min(rect.width - 24, ev.clientX - rect.left)),
      y: Math.max(54, Math.min(rect.height - 24, ev.clientY - rect.top)),
      w: rect.width || 344,
      h: rect.height || 460,
    };
  }

  yarnBall.addEventListener('pointerdown', (ev) => {
    ev.stopPropagation();
    sim.yarnDragging = true;
    sim.forcedAction = null;
    yarnBall.setPointerCapture(ev.pointerId);
  });
  stageCard.addEventListener('pointermove', (ev) => {
    const pt = localPoint(ev);
    if (sim.yarnDragging) {
      sim.yarnX = pt.x;
      sim.yarnY = pt.y;
    } else {
      sim.hoverActive = true;
      sim.hoverX = pt.x;
      sim.hoverY = pt.y;
    }
  });
  const endDrag = () => {
    if (sim.yarnDragging) {
      sim.yarnDragging = false;
      triggerPreview('both', false);
    }
  };
  yarnBall.addEventListener('pointerup', endDrag);
  yarnBall.addEventListener('pointercancel', endDrag);
  stageCard.addEventListener('pointerleave', () => {
    sim.hoverActive = false;
  });
  window.addEventListener('pointermove', (ev) => {
    const rect = stageCard.getBoundingClientRect();
    sim.winPtrActive = true;
    sim.winPtrX = ev.clientX - rect.left;
    sim.winPtrY = ev.clientY - rect.top;
  });
  document.addEventListener('mouseleave', () => {
    sim.winPtrActive = false;
  });
  stageCard.addEventListener('pointerdown', (ev) => {
    if (ev.target === yarnBall || yarnBall.contains(ev.target)) return;
    if (ev.button === 0) {
      sim.leftHeld = true;
      const pt = localPoint(ev);
      if (settings.activeToy === 'fish') {
        const d = Math.hypot(pt.x - sim.x, pt.y - sim.y);
        sim.fish = {
          x: pt.x,
          y: pt.y,
          stage: d < 120 ? 'pounce' : 'sniff',
          t: 0,
        };
        sim.forcedAction = null;
        return;
      }
      if (settings.activeToy === 'laser') {
        sim.hoverActive = true;
        sim.hoverX = pt.x;
        sim.hoverY = pt.y;
        sim.forcedAction = null;
        return;
      }
      triggerPreview('left', false);
    } else if (ev.button === 1) {
      ev.preventDefault();
      triggerPreview('both', false);
    } else if (ev.button === 2) triggerPreview('right', false);
  });
  window.addEventListener('pointerup', (ev) => {
    if (ev.button === 0) sim.leftHeld = false;
  });
  stageCard.addEventListener('contextmenu', (ev) => ev.preventDefault());
  stageCard.addEventListener('wheel', (ev) => {
    ev.preventDefault();
    sim.rollDir = ev.deltaY < 0 ? -1 : 1;
    triggerPreview('roll', false);
  }, { passive: false });

  function renderHeader() {
    topbar.innerHTML = '';
    const brand = el('div', { className: 'brand' }, [brandLogo(), el('span', { textContent: 'Popurrs' })]);
    const tabBar = el('nav', { className: 'tabs', 'aria-label': '设置分页' }, [
      ['actions', '动作图鉴'],
      ['looks', '外观与装扮'],
      ['system', '习惯与系统'],
    ].map(([id, label]) =>
      el('button', {
        type: 'button',
        className: `tab-btn${activeTab === id ? ' active' : ''}`,
        textContent: label,
        onClick: () => {
          activeTab = id;
          renderHeader();
          renderRightPane();
        },
      }),
    ));
    const visBtn = el('button', {
      type: 'button',
      className: `vis-pill${settings.visible ? '' : ' hidden'}`,
      onClick: () => saveSettings({ visible: !settings.visible }, settings.visible ? '已隐藏桌宠' : '已显示桌宠'),
    }, [el('span', { className: 'dot' }), el('span', { textContent: settings.visible ? '桌宠显示中' : '桌宠已隐藏' })]);
    topbar.appendChild(brand);
    topbar.appendChild(tabBar);
    topbar.appendChild(visBtn);
  }

  function renderActionsTab() {
    return el('div', {}, [
      el('div', { className: 'pane-head' }, [
        el('h2', { className: 'pane-title', textContent: '21 项互动动作图鉴' }),
        el('p', { className: 'pane-desc', textContent: '点任意卡片，左侧预览台和桌面猫咪会一起演示给你看。' }),
      ]),
      el('div', { className: 'action-grid' }, ACTIONS.map((a) =>
        el('button', {
          type: 'button',
          className: `action-card${selectedAction === a.id ? ' active' : ''}`,
          onClick: () => triggerPreview(a.id, true),
        }, [
          el('div', { className: 'action-card-top' }, [
            el('span', { className: 'action-name', textContent: a.name }),
            el('span', { className: 'action-tag', textContent: a.tag }),
          ]),
          el('div', { className: 'action-hint', textContent: a.hint }),
        ]),
      )),
    ]);
  }

  function renderLooksTab() {
    const coatSection = el('div', { className: 'section-block' }, [
      el('div', { className: 'section-label' }, [
        el('span', { textContent: '毛色' }),
        el('span', { className: 'section-note', textContent: '5 种毛色实时切换' }),
      ]),
      el('div', { className: 'coat-grid' }, COAT_LIST.map((c) =>
        el('button', {
          type: 'button',
          className: `coat-card${settings.coat === c.id ? ' active' : ''}`,
          onClick: () => saveSettings({ coat: c.id }, `已切换为${c.label}`),
        }, [
          el('span', { className: 'swatch', style: `background:${c.swatch}` }),
          el('span', { textContent: c.label }),
          el('span', { className: 'coat-trait', textContent: c.trait }),
        ]),
      )),
    ]);

    const makeSlotControl = (label, key, opts) => el('div', {}, [
      el('div', { className: 'section-note', style: 'margin-bottom:4px', textContent: label }),
      el('div', { className: 'pill-row' }, opts.map(([id, text]) => el('button', {
        type: 'button',
        className: `pill-btn${settings[key] === id ? ' active' : ''}`,
        textContent: text,
        onClick: () => saveSettings({ [key]: id }),
      }))),
    ]);

    const presetRow = el('div', { className: 'section-block' }, [
      el('div', { className: 'section-label' }, [
        el('span', { textContent: '快速套装与配饰' }),
        el('span', { className: 'section-note', textContent: '5 大独立锚点自由混搭' }),
      ]),
      el('div', { className: 'pill-row', style: 'margin-bottom:10px' }, [
        el('button', {
          type: 'button',
          className: 'btn-secondary',
          textContent: '文艺贝雷套',
          onClick: () => saveSettings({ hat: 'a', glasses: 'none', neck: 'a', clothes: 'none', socks: 'none' }, '已穿戴文艺贝雷套'),
        }),
        el('button', {
          type: 'button',
          className: 'btn-secondary',
          textContent: '学院毛衣套',
          onClick: () => saveSettings({ hat: 'none', glasses: 'a', neck: 'b', clothes: 'a', socks: 'a' }, '已穿戴学院毛衣套'),
        }),
        el('button', {
          type: 'button',
          className: 'btn-secondary',
          textContent: '小国王披风套',
          onClick: () => saveSettings({ hat: 'b', glasses: 'none', neck: 'none', clothes: 'b', socks: 'b' }, '已穿戴小国王披风套'),
        }),
        el('button', {
          type: 'button',
          className: 'btn-secondary',
          textContent: '清空配饰',
          onClick: () => saveSettings({ hat: 'none', glasses: 'none', neck: 'none', clothes: 'none', socks: 'none' }, '已清空配饰'),
        }),
      ]),
      el('div', { className: 'two-col-controls' }, [
        makeSlotControl('头顶帽子', 'hat', [['none', '无'], ['a', '红贝雷帽'], ['b', '小皇冠']]),
        makeSlotControl('面部眼镜', 'glasses', [['none', '无'], ['a', '金框眼镜'], ['b', '酷墨镜']]),
        makeSlotControl('颈部配饰', 'neck', [['none', '无'], ['a', '粉领结'], ['b', '蓝围巾']]),
        makeSlotControl('躯干衣服', 'clothes', [['none', '无'], ['a', '条纹毛衣'], ['b', '小红披风']]),
        makeSlotControl('四爪袜靴', 'socks', [['none', '无'], ['a', '条纹袜'], ['b', '小黄靴']]),
      ]),
    ]);

    const exprSection = el('div', { className: 'section-block' }, [
      el('div', { className: 'section-label' }, [
        el('span', { textContent: '表情心情' }),
        el('span', { className: 'section-note', textContent: '独立叠加层，不打断走跑坐睡动作' }),
      ]),
      el('div', { className: 'pill-row' }, EXPRESSION_LIST.map((e) =>
        el('button', {
          type: 'button',
          className: `pill-btn${settings.expr === e.id ? ' active' : ''}`,
          textContent: e.label,
          onClick: () => saveSettings({ expr: e.id }, `表情：${e.label}`),
        }),
      )),
    ]);

    const eyeGlowSection = el('div', { className: 'section-block' }, [
      el('div', { className: 'section-label' }, [
        el('span', { textContent: '瞳色与夜光' }),
        el('span', { className: 'section-note', textContent: '支持异瞳与深色桌面微光边' }),
      ]),
      el('div', { className: 'pill-row', style: 'margin-bottom:8px' }, EYE_COLOR_LIST.map((e) =>
        el('button', {
          type: 'button',
          className: `pill-btn${settings.eyeColor === e.id ? ' active' : ''}`,
          textContent: e.label,
          onClick: () => saveSettings({ eyeColor: e.id }, `瞳色：${e.label}`),
        }),
      )),
      el('div', { className: 'pill-row' }, [
        el('button', {
          type: 'button',
          className: `pill-btn${settings.glowRim ? ' active' : ''}`,
          textContent: settings.glowRim ? '夜光微光边：已开启' : '夜光微光边：关闭',
          onClick: () => saveSettings({ glowRim: !settings.glowRim }, settings.glowRim ? '已关闭夜光描边' : '已开启夜光描边'),
        }),
      ]),
    ]);

    const sizeSection = el('div', { className: 'section-block', style: 'margin-bottom:0' }, [
      el('div', { className: 'section-label' }, [
        el('span', { textContent: '桌宠大小' }),
        el('span', { className: 'section-note', textContent: '立即调整桌面窗口尺寸' }),
      ]),
      el('div', { className: 'pill-row' }, [
        [96, '小 96px'],
        [128, '中 128px'],
        [160, '大 160px'],
      ].map(([sz, label]) => el('button', {
        type: 'button',
        className: `pill-btn${settings.size === sz ? ' active' : ''}`,
        textContent: label,
        onClick: () => saveSettings({ size: sz }, `桌宠尺寸：${sz}px`),
      }))),
    ]);

    return el('div', {}, [
      el('div', { className: 'pane-head' }, [
        el('h2', { className: 'pane-title', textContent: '外观与装扮' }),
        el('p', { className: 'pane-desc', textContent: '所有选择即时同步到桌面，并自动保存到本地配置。' }),
      ]),
      coatSection,
      presetRow,
      eyeGlowSection,
      exprSection,
      sizeSection,
    ]);
  }

  function makeToggleRow(title, desc, value, onToggle) {
    return el('div', { className: 'toggle-row' }, [
      el('div', {}, [
        el('div', { className: 'toggle-title', textContent: title }),
        el('div', { className: 'toggle-desc', textContent: desc }),
      ]),
      el('button', {
        type: 'button',
        role: 'switch',
        'aria-checked': String(Boolean(value)),
        'aria-label': title,
        className: `switch${value ? ' on' : ''}`,
        onClick: onToggle,
      }),
    ]);
  }

  function renderSystemTab() {
    const volText = el('span', { className: 'volume-val', textContent: `${settings.volume}%` });
    const slider = el('input', {
      type: 'range',
      min: '0',
      max: '100',
      step: '5',
      value: String(settings.volume),
      'aria-label': '提示音音量',
    });
    slider.addEventListener('input', () => {
      volText.textContent = `${slider.value}%`;
    });
    slider.addEventListener('change', () => {
      saveSettings({ volume: Number(slider.value) }, Number(slider.value) === 0 ? '已静音' : `音量已设为 ${slider.value}%`);
    });

    const sfxChips = [
      ['sfxMeow', '调音量喵叫'],
      ['sfxClick', '拍爪点击'],
      ['sfxMood', '呼噜与喂食'],
      ['sfxMotion', '滚轮与拖拽'],
    ].map(([key, label]) => el('button', {
      type: 'button',
      className: `pill-btn${settings[key] ? ' active' : ''}`,
      textContent: label,
      onClick: () => saveSettings({ [key]: !settings[key] }, `${label}：${settings[key] ? '已静音' : '已开启'}`),
    }));

    const soundBlock = el('div', { className: 'section-block' }, [
      el('div', { className: 'section-label' }, [
        el('span', { textContent: '本地提示音音量与分项开关' }),
        el('span', { className: 'section-note', textContent: '调成 0% 可完全静音' }),
      ]),
      el('div', { className: 'volume-row', style: 'margin-bottom:10px' }, [
        slider,
        volText,
        el('button', {
          type: 'button',
          className: 'btn-secondary',
          textContent: '试听',
          onClick: () => triggerPreview('meow', true),
        }),
      ]),
      el('div', { className: 'pill-row' }, sfxChips),
    ]);

    const toyBlock = el('div', { className: 'section-block' }, [
      el('div', { className: 'section-label' }, [
        el('span', { textContent: '互动道具（激光 / 小鱼干）' }),
        el('span', { className: 'section-note', textContent: '长按右键 + 滚轮快速切换，左键长按交互' }),
      ]),
      el('div', { style: 'display:flex;flex-wrap:wrap;align-items:center;justify-content:space-between;gap:8px;margin-bottom:8px' }, [
        el('div', { style: 'display:flex;align-items:center;gap:6px;flex-wrap:nowrap' }, [
          el('span', { className: 'section-note', textContent: '当前道具' }),
          el('div', { className: 'pill-row' }, [
            ['none', '跟随'],
            ['laser', '逗猫激光'],
            ['fish', '小鱼干'],
          ].map(([id, label]) => el('button', {
            type: 'button',
            className: `pill-btn${settings.activeToy === id ? ' active' : ''}`,
            textContent: label,
            onClick: () => saveSettings({ activeToy: id }, `已切换道具：${label}`),
          }))),
        ]),
        el('div', { style: 'display:flex;align-items:center;gap:6px;flex-wrap:nowrap' }, [
          el('span', { className: 'section-note', textContent: '光斑' }),
          el('div', { className: 'pill-row' }, [
            ['red', '红'],
            ['green', '绿'],
            ['amber', '黄'],
          ].map(([id, label]) => el('button', {
            type: 'button',
            className: `pill-btn${(settings.laserDot === 'none' ? 'red' : settings.laserDot) === id ? ' active' : ''}`,
            textContent: label,
            onClick: () => saveSettings({ laserDot: id }, `激光颜色：${label}光`),
          }))),
        ]),
      ]),
      el('div', {
        className: 'section-note',
        textContent: '用法：桌面任意位置长按右键并滚动滚轮切换道具；切到激光后长按左键引猫追赶、停下会扑；切到小鱼干后长按左键放下，远了会闻味 → 星星眼流口水 → 冲吃。',
      }),
    ]);

    const behaviorBlock = el('div', { className: 'section-block' }, [
      el('div', { className: 'section-label' }, [
        el('span', { textContent: '行为与休息节奏' }),
        el('span', { className: 'section-note', textContent: '跟随距离与发呆节奏' }),
      ]),
      el('div', { className: 'two-col-controls' }, [
        el('div', {}, [
          el('div', { className: 'section-note', style: 'margin-bottom:4px', textContent: '跟随距离' }),
          el('div', { className: 'pill-row' }, [
            ['close', '贴近'],
            ['normal', '标准'],
            ['far', '稍远'],
          ].map(([id, label]) => el('button', {
            type: 'button',
            className: `pill-btn${settings.followDistance === id ? ' active' : ''}`,
            textContent: label,
            onClick: () => saveSettings({ followDistance: id }, `跟随距离：${label}`),
          }))),
        ]),
        el('div', {}, [
          el('div', { className: 'section-note', style: 'margin-bottom:4px', textContent: '发呆休息节奏' }),
          el('div', { className: 'pill-row' }, [
            ['fast', '偏快'],
            ['normal', '标准'],
            ['slow', '偏慢'],
          ].map(([id, label]) => el('button', {
            type: 'button',
            className: `pill-btn${settings.idlePace === id ? ' active' : ''}`,
            textContent: label,
            onClick: () => saveSettings({ idlePace: id }, `休息节奏：${label}`),
          }))),
        ]),
      ]),
    ]);

    const toggleBlock = el('div', { className: 'section-block' }, [
      el('div', { className: 'toggle-list' }, [
        makeToggleRow(
          '停靠右下角',
          '开启后猫咪安静待在任务栏上方，不再跟着鼠标满屏跑',
          settings.park,
          () => saveSettings({ park: !settings.park }, settings.park ? '已恢复跟随鼠标' : '已停靠在右下角'),
        ),
        makeToggleRow(
          '打字与选字半透明避让',
          '打字、选中文字或在应用内长按时自动变淡避让；拖文件与拖窗口保持清晰（绝不读取按键或文字内容）',
          settings.typingGhostEnabled,
          () => saveSettings({ typingGhostEnabled: !settings.typingGhostEnabled }),
        ),
        makeToggleRow(
          '专注模式',
          '全程静音、不追鼠标；趴在当前窗口或全屏顶边安静陪伴，眼睛会温柔跟随指针移动',
          settings.quiet,
          () => saveSettings({ quiet: !settings.quiet }, settings.quiet ? '已退出专注模式' : '已开启专注模式（全屏也可趴顶边陪伴）'),
        ),
        makeToggleRow(
          '开机自动启动',
          '登录 Windows 后自动在右下角托盘静默启动',
          settings.autostart,
          () => saveSettings({ autostart: !settings.autostart }, settings.autostart ? '已关闭开机自启' : '已开启开机自启'),
        ),
      ]),
    ]);

    const privacyHint = el('div', {
      className: 'hint-banner',
      textContent: '隐私边界：只读鼠标位置与系统音量状态；绝不记录键盘内容、不截屏、不修改系统音量、不联网上传任何数据。关闭本面板后不会占用额外内存，随时左键点击右下角托盘图标即可再次打开。',
    });

    return el('div', {}, [
      el('div', { className: 'pane-head' }, [
        el('h2', { className: 'pane-title', textContent: '习惯与系统' }),
        el('p', { className: 'pane-desc', textContent: '改动会自动保存，下次启动保持当前设置。' }),
      ]),
      soundBlock,
      toyBlock,
      behaviorBlock,
      toggleBlock,
      privacyHint,
    ]);
  }

  function renderRightPane() {
    rightCol.innerHTML = '';
    if (activeTab === 'actions') rightCol.appendChild(renderActionsTab());
    else if (activeTab === 'looks') rightCol.appendChild(renderLooksTab());
    else rightCol.appendChild(renderSystemTab());
  }

  renderHeader();
  renderRightPane();

  if (native) {
    listen('settings-updated', (ev) => {
      if (ev.payload) {
        settings = sanitizeLocal(ev.payload);
        renderHeader();
        renderRightPane();
      }
    }).catch(console.warn);
  }

  // Smooth live preview loop inside the studio mat
  let lastFrame = performance.now();
  function animate(now) {
    requestAnimationFrame(animate);
    const dt = Math.min(0.05, Math.max(0.001, (now - lastFrame) / 1000));
    lastFrame = now;

    const w = stageCard.clientWidth || 344;
    const h = stageCard.clientHeight || 420;
    let action = 'idle';
    let targetX = sim.x;
    let targetY = sim.y;
    let drawLine = false;

    if (sim.forcedAction && now < sim.forcedUntil) {
      action = sim.forcedAction;
      const meta = ACTIONS.find((a) => a.id === action) || ACTIONS[0];
      const durSec = Math.max(0.45, meta.dur / 1000);
      sim.phase = ((sim.phase + dt / durSec) % 1);
      sim.gait = action === 'run' ? 1.5 : action === 'stretch' ? 1.25 : 1.0;
      if (action === 'feed' && sim.phase >= 0.45) {
        sim.heading += (1.24 - sim.heading) * (1 - Math.exp(-8 * dt));
      }
    } else if (settings.quiet && !sim.yarnDragging) {
      action = 'lie';
      const cx = w * 0.5;
      const cy = h * 0.48;
      const dx = cx - sim.x;
      const dy = cy - sim.y;
      if (Math.hypot(dx, dy) > 1.5) {
        const f = 1 - Math.exp(-6.5 * dt);
        sim.x += dx * f;
        sim.y += dy * f;
      }
      sim.heading += (1.57 - sim.heading) * (1 - Math.exp(-8 * dt));
      sim.phase = (sim.phase + dt / 2.8) % 1;
      sim.gait = 1.0;
    } else if (sim.yarnDragging) {
      action = 'stretch';
      targetX = sim.yarnX;
      targetY = sim.yarnY;
      drawLine = true;
      const dx = targetX - sim.x;
      const dy = targetY - sim.y;
      const dist = Math.hypot(dx, dy);
      if (dist > 4) {
        sim.heading = Math.atan2(dy, dx);
        const f = 1 - Math.exp(-8.5 * dt);
        sim.x += dx * f;
        sim.y += dy * f;
        sim.gait = Math.min(2.2, Math.max(0.75, (dist * 8.5) / 130));
        sim.phase = (sim.phase + dt * sim.gait / 0.48) % 1;
      } else {
        sim.gait = 0;
      }
    } else if (sim.fish && settings.activeToy === 'fish') {
      const fObj = sim.fish;
      fObj.t += dt;
      const dx = fObj.x - sim.x;
      const dy = fObj.y - sim.y;
      const d = Math.hypot(dx, dy);
      if (fObj.stage === 'sniff') {
        action = 'sniff';
        sim.gait = 1.05;
        const side = Math.sin(fObj.t * 4.0) * 18;
        if (d > 105) {
          const nx = dx / d;
          const ny = dy / d;
          sim.x += (nx * 90 - ny * side) * dt;
          sim.y += (ny * 90 + nx * side) * dt;
          sim.heading = Math.atan2(dy, dx);
        } else {
          fObj.stage = 'drool';
          fObj.t = 0;
        }
        sim.phase = (sim.phase + dt / 1.45) % 1;
      } else if (fObj.stage === 'drool') {
        action = 'drool';
        sim.heading = Math.sin(Math.atan2(dy, dx)) < 0.45 ? (dx < 0 ? 2.05 : 1.1) : Math.atan2(dy, dx);
        sim.phase = (sim.phase + dt / 1.05) % 1;
        if (fObj.t >= 1.05) {
          fObj.stage = 'run';
          fObj.t = 0;
        }
      } else if (fObj.stage === 'run') {
        action = 'run';
        sim.gait = 1.5;
        if (d > 26) {
          sim.x += (dx / d) * 240 * dt;
          sim.y += (dy / d) * 240 * dt;
          sim.heading = Math.atan2(dy, dx);
        } else {
          fObj.stage = 'feed';
          fObj.t = 0;
        }
        sim.phase = (sim.phase + dt * 1.5 / 0.42) % 1;
      } else if (fObj.stage === 'pounce') {
        action = 'pounce';
        sim.heading = Math.atan2(dy, dx);
        sim.x += dx * Math.min(1, dt * 7);
        sim.y += dy * Math.min(1, dt * 7);
        sim.phase = Math.min(0.99, fObj.t / 0.56);
        if (fObj.t >= 0.56) {
          fObj.stage = 'feed';
          fObj.t = 0;
        }
      } else {
        action = 'feed';
        sim.phase = Math.min(0.99, fObj.t / 4.4);
        sim.heading = sim.phase >= 0.45 ? 1.24 : (dx < 0 ? 2.20 : 0.94);
        if (fObj.t >= 4.4) sim.fish = null;
      }
    } else if (sim.hoverActive && (settings.activeToy !== 'laser' || sim.leftHeld)) {
      targetX = sim.hoverX;
      targetY = sim.hoverY;
      const dx = targetX - sim.x;
      const dy = targetY - sim.y;
      const dist = Math.hypot(dx, dy);
      if (dist > 14) {
        action = dist > 95 ? 'run' : 'walk';
        sim.heading = Math.atan2(dy, dx);
        const f = 1 - Math.exp(-7.5 * dt);
        sim.x += dx * f;
        sim.y += dy * f;
        sim.gait = action === 'run' ? 1.6 : 1.1;
        sim.phase = (sim.phase + dt * sim.gait / (action === 'run' ? 0.42 : 0.62)) % 1;
      } else {
        action = 'idle';
        sim.phase = (sim.phase + dt / 4.0) % 1;
      }
    } else {
      sim.forcedAction = null;
      action = 'idle';
      // Drift gently back to studio mat center
      const cx = w * 0.46;
      const cy = h * 0.56;
      const dx = cx - sim.x;
      const dy = cy - sim.y;
      if (Math.hypot(dx, dy) > 2) {
        sim.x += dx * (1 - Math.exp(-4.5 * dt));
        sim.y += dy * (1 - Math.exp(-4.5 * dt));
      }
      sim.heading += (2.15 - sim.heading) * (1 - Math.exp(-5 * dt));
      sim.phase = (sim.phase + dt / 4.0) % 1;
    }

    previewCanvas.style.left = `${sim.x.toFixed(1)}px`;
    previewCanvas.style.top = `${sim.y.toFixed(1)}px`;
    yarnBall.style.left = `${sim.yarnX.toFixed(1)}px`;
    yarnBall.style.top = `${sim.yarnY.toFixed(1)}px`;

    if (drawLine) {
      yarnLine.setAttribute('d', `M ${sim.x.toFixed(1)} ${sim.y.toFixed(1)} Q ${((sim.x + sim.yarnX) * 0.5).toFixed(1)} ${((sim.y + sim.yarnY) * 0.5 - 18).toFixed(1)} ${sim.yarnX.toFixed(1)} ${sim.yarnY.toFixed(1)}`);
      yarnLine.style.opacity = '1';
    } else {
      yarnLine.style.opacity = '0';
    }

    const focusPreview = settings.quiet && !(sim.forcedAction && now < sim.forcedUntil) && !sim.yarnDragging;
    const lookDx = focusPreview
      ? (sim.winPtrActive ? sim.winPtrX - sim.x : 0)
      : ((sim.yarnDragging || sim.hoverActive) ? ((sim.yarnDragging ? sim.yarnX : sim.hoverX) - sim.x) : 0);
    const lookDy = focusPreview
      ? (sim.winPtrActive ? sim.winPtrY - sim.y : 0)
      : ((sim.yarnDragging || sim.hoverActive) ? ((sim.yarnDragging ? sim.yarnY : sim.hoverY) - sim.y) : 0);
    const lookDist = Math.hypot(lookDx, lookDy);
    const eyeLookX = focusPreview
      ? (sim.winPtrActive ? Math.max(-1, Math.min(1, (lookDx / (Math.abs(lookDx) + 180)) * 1.25)) : 0)
      : (lookDist > 10 ? Math.max(-1, Math.min(1, lookDx / 120)) : 0);
    const eyeLookY = focusPreview
      ? (sim.winPtrActive ? Math.max(-1, Math.min(1, (lookDy / (Math.abs(lookDy) + 180)) * 1.25)) : 0)
      : (lookDist > 10 ? Math.max(-1, Math.min(1, lookDy / 120)) : 0);

    const headTarget = focusPreview
      ? (sim.heading - eyeLookX * 0.56)
      : ((sim.yarnDragging || sim.hoverActive)
          ? Math.atan2((sim.yarnDragging ? sim.yarnY : sim.hoverY) - sim.y, (sim.yarnDragging ? sim.yarnX : sim.hoverX) - sim.x)
          : sim.heading);
    const hWrap = (a) => { while (a > Math.PI) a -= Math.PI * 2; while (a < -Math.PI) a += Math.PI * 2; return a; };
    sim.headHeading += hWrap(headTarget - sim.headHeading) * (1 - Math.exp(-16 * dt));
    const headYaw = sim.forcedAction && ['roll', 'fall'].includes(sim.forcedAction)
      ? 0
      : Math.max(focusPreview ? -0.56 : -0.52, Math.min(focusPreview ? 0.56 : 0.52, hWrap(sim.headHeading - sim.heading)));

    const inlineLaser = settings.activeToy === 'laser' && sim.leftHeld && sim.hoverActive;
    if (sim.fish && settings.activeToy === 'fish' && !(sim.fish.stage === 'feed' && sim.phase >= 0.45)) {
      stageProp.style.display = 'block';
      stageProp.style.left = `${sim.fish.x.toFixed(1)}px`;
      stageProp.style.top = `${sim.fish.y.toFixed(1)}px`;
      stagePropCtx.clearRect(0, 0, stageProp.width, stageProp.height);
      const bite = sim.fish.stage === 'feed' ? Math.max(0, Math.min(1, (sim.phase - 0.10) / 0.34)) : 0;
      drawDetailedFish(stagePropCtx, {
        x: 64,
        y: 68,
        scale: 1.55,
        bite,
        timeSec: now * 0.001,
        showAroma: true,
        showCrumbs: true,
      });
    } else {
      stageProp.style.display = 'none';
    }
    sdf.draw({
      action,
      heading: sim.heading,
      headYaw,
      eyeLookX,
      eyeLookY,
      cursorDx: Math.max(-0.8, Math.min(0.8, lookDx / 90)),
      cursorDy: Math.max(-0.8, Math.min(0.8, lookDy / 90)),
      phase: sim.phase,
      gait: sim.gait,
      rollDir: sim.rollDir,
      coat: settings.coat,
      expr: settings.expr === 'auto' ? '' : settings.expr,
      eyeColor: settings.eyeColor,
      glowRim: settings.glowRim,
      laserDot: inlineLaser ? (settings.laserDot === 'none' ? 'red' : settings.laserDot) : 'none',
      inlineLaser,
      activeToy: settings.activeToy,
      hat: settings.hat,
      glasses: settings.glasses,
      neck: settings.neck,
      clothes: settings.clothes,
      socks: settings.socks,
      fixed: !native && qs.has('action'),
    });
  }
  requestAnimationFrame(animate);
}
