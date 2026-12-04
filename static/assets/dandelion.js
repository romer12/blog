// 首页背景：蒲公英种子随风飘动（Canvas 2D，无依赖）。
// 画布由 templates::layout 插在 <body> 第一个子元素（仅首页），样式见 .dandelion-bg：
// position: fixed; inset: 0; z-index: -1; pointer-events: none —— 永远在内容层下面，
// header / 文章列表 / 侧栏都是不透明或半透明的上层，不会被盖住。
//
// 默认值按首页观感调过：密度 0.3×、风力 0.1×（很淡、很慢，只当氛围）。
// 想临时试别的强度：/?dandelion=0.6,0.35（密度,风力）。
(function () {
  'use strict';

  var canvas = document.getElementById('dandelionBg');
  if (!canvas) return;

  var ctx = canvas.getContext('2d');
  if (!ctx) return;

  /* ---------------- 可调参数 ---------------- */
  var DENSITY = 0.3;   // 密度基准倍率
  var WIND = 0.1;      // 风力基准倍率
  var BASE_SIZE = 42;  // 伞盖直径（CSS px），比 demo 小一点，当背景不抢眼
  var VARIANTS = 4;    // 预渲染几种形态
  var PAD = 12;

  // 允许用 URL 参数临时覆盖，方便不重建就调参
  (function readParams() {
    var m = /[?&]dandelion=([^&]+)/.exec(location.search);
    if (!m) return;
    var parts = decodeURIComponent(m[1]).split(',');
    var d = parseFloat(parts[0]);
    var w = parseFloat(parts[1]);
    if (isFinite(d) && d > 0) DENSITY = Math.min(d, 3);
    if (isFinite(w) && w >= 0) WIND = Math.min(w, 3);
  })();

  /* ---------------- 两套配色：跟随站点明暗主题 ---------------- */
  var PALETTES = {
    dark: {
      filament: 'rgba(226, 245, 236, 0.72)',
      filamentSoft: 'rgba(226, 245, 236, 0.20)',
      stem: 'rgba(196, 226, 212, 0.40)',
      seed: 'rgba(232, 248, 241, 0.80)',
      glow: 'rgba(86, 232, 172, 0.10)'
    },
    light: {
      filament: 'rgba(96, 120, 110, 0.50)',
      filamentSoft: 'rgba(96, 120, 110, 0.14)',
      stem: 'rgba(96, 120, 110, 0.32)',
      seed: 'rgba(64, 90, 80, 0.62)',
      glow: 'rgba(52, 150, 116, 0.08)'
    }
  };

  var state = {
    w: 0,
    h: 0,
    dpr: 1,
    theme: 'dark',
    paused: false,
    reduced: false,
    t: 0,
    last: 0,
    seeds: [],
    sprites: [],
    wind: { x: 0, y: 0 },
    pointer: { x: -999, y: -999, lastX: -999, lastY: -999, power: 0 }
  };

  /* ---------------- 离屏贴图：一颗种子渲染一次，之后只做 drawImage ---------------- */
  function drawFilaments(g, palette, r, seed, count, lenBase, lenVar, alpha, width) {
    for (var i = 0; i < count; i++) {
      var p = count === 1 ? 0.5 : i / (count - 1);
      // 冠毛扇形：-165° ~ -15°，两端略收，读起来像一个伞盖而不是半圆
      var ang = (-165 + p * 150) * Math.PI / 180;
      var wobble = Math.sin(i * 2.399 + seed) * lenVar;
      var len = r * (lenBase + wobble);
      var ex = Math.cos(ang) * len;
      var ey = Math.sin(ang) * len;

      g.globalAlpha = alpha;
      g.strokeStyle = (i % 2 === 0) ? palette.filament : palette.filamentSoft;
      g.lineWidth = width;
      g.beginPath();
      g.moveTo(0, 0);
      // 控制点偏垂直：冠毛先从中心向上抽出、再向外铺开，形成伞状穹顶
      g.quadraticCurveTo(ex * 0.22, ey * 0.86, ex, ey);
      g.stroke();
    }
    g.globalAlpha = 1;
  }

  function makeSprite(palette, size, variant, dpr) {
    var box = size + PAD * 2;
    var c = document.createElement('canvas');
    c.width = Math.round(box * dpr);
    c.height = Math.round(box * dpr);

    var g = c.getContext('2d');
    g.scale(dpr, dpr);
    g.translate(box / 2, box / 2);

    var r = size / 2;
    var stemLen = size * 0.30;

    // 伞心的一层柔光，让中心不那么空
    var glow = g.createRadialGradient(0, -r * 0.3, 0, 0, -r * 0.3, r * 1.05);
    glow.addColorStop(0, palette.glow);
    glow.addColorStop(1, 'rgba(0,0,0,0)');
    g.fillStyle = glow;
    g.beginPath();
    g.arc(0, -r * 0.3, r * 1.05, 0, Math.PI * 2);
    g.fill();

    // 冠毛：主股 + 两层细绒，靠轻微模糊叠出蓬松感
    g.lineCap = 'round';
    g.filter = 'none';
    drawFilaments(g, palette, r, variant, 24, 0.92, 0.08, 1, 0.8);
    g.filter = 'blur(0.55px)';
    drawFilaments(g, palette, r, variant + 11, 20, 0.78, 0.10, 0.55, 0.7);
    drawFilaments(g, palette, r, variant + 23, 12, 0.58, 0.08, 0.42, 0.7);
    g.filter = 'none';

    // 花茎
    g.globalAlpha = 1;
    g.strokeStyle = palette.stem;
    g.lineWidth = 1.1;
    g.beginPath();
    g.moveTo(0, 0);
    g.lineTo(0, stemLen);
    g.stroke();

    // 种子本体（细长的小纺锤）
    g.fillStyle = palette.seed;
    g.beginPath();
    g.ellipse(0, stemLen + 2.4, 1.35, 3.1, 0, 0, Math.PI * 2);
    g.fill();

    return { canvas: c, box: box };
  }

  function buildSprites() {
    var palette = PALETTES[state.theme] || PALETTES.dark;
    state.sprites = [];
    for (var v = 0; v < VARIANTS; v++) {
      state.sprites.push(makeSprite(palette, BASE_SIZE, v, state.dpr));
    }
  }

  /* ---------------- 单颗种子的随机参数 ---------------- */
  function resetSeed(s, fromEdge) {
    s.scale = 0.5 + Math.random() * 0.62;
    s.variant = (Math.random() * VARIANTS) | 0;
    s.dir = Math.random() < 0.5 ? 1 : -1;       // 左右镜像，避免整齐划一
    s.phase = Math.random() * Math.PI * 2;
    s.swayFreq = 0.5 + Math.random() * 1.0;
    s.swayAmp = 0.06 + Math.random() * 0.16;
    s.baseTilt = (Math.random() - 0.5) * 0.5;
    s.fall = 6 + Math.random() * 11;            // 自身下沉速度
    s.drift = 0.72 + Math.random() * 0.75;      // 对风的响应强度
    s.tilt = s.baseTilt;
    s.vx = 0;
    s.vy = 0;

    if (!fromEdge) {
      s.x = Math.random() * state.w;
      s.y = Math.random() * state.h;
      return;
    }

    // 从迎风侧补进来
    var fromLeft = state.wind.x >= 0;
    s.x = fromLeft ? -60 - Math.random() * 90 : state.w + 60 + Math.random() * 90;
    s.y = Math.random() * (state.h + 80) - 40;
  }

  function seedCount() {
    var base = (state.w * state.h) / 15000;
    base = Math.max(22, Math.min(160, base));
    // 密度 0.3× 在手机上只剩个位数，给一个下限保证还能看出是蒲公英
    return Math.max(10, Math.round(base * DENSITY));
  }

  function syncSeedCount() {
    var target = seedCount();
    while (state.seeds.length < target) {
      var s = {};
      resetSeed(s, false);
      state.seeds.push(s);
    }
    if (state.seeds.length > target) state.seeds.length = target;
  }

  /* ---------------- 画布尺寸 ---------------- */
  function resize() {
    state.dpr = Math.min(window.devicePixelRatio || 1, 2);
    state.w = window.innerWidth;
    state.h = window.innerHeight;

    canvas.width = Math.round(state.w * state.dpr);
    canvas.height = Math.round(state.h * state.dpr);
    ctx.setTransform(state.dpr, 0, 0, state.dpr, 0, 0);

    buildSprites();
    syncSeedCount();

    if (state.reduced) render();
  }

  /* ---------------- 风场 ---------------- */
  function updateWind(t) {
    // 基础风：低频正弦叠加，看起来像忽大忽小的自然风
    var gust = 1 + 0.85 * Math.max(0, Math.sin(t * 0.17) * 0.6 + Math.sin(t * 0.043 + 1.1) * 0.4);
    var baseX = 13 + Math.sin(t * 0.13) * 8 + Math.sin(t * 0.037 + 1.7) * 6;
    var baseY = Math.sin(t * 0.091 + 0.6) * 2.6;

    state.wind.x = baseX * gust * WIND;
    state.wind.y = baseY * WIND;
  }

  /* ---------------- 更新 ---------------- */
  function update(dt) {
    var t = state.t;
    updateWind(t);

    var w = state.w;
    var h = state.h;
    var ptr = state.pointer;
    ptr.power *= Math.pow(0.0025, dt); // 指针速度衰减

    for (var i = 0; i < state.seeds.length; i++) {
      var s = state.seeds[i];

      // 向目标速度靠拢：小的种子对风的响应更慢，形成景深
      var targetX = state.wind.x * s.drift * (0.55 + s.scale * 0.6);
      var targetY = state.wind.y * s.drift + s.fall;
      var ease = 1.4 * dt;

      s.vx += (targetX - s.vx) * ease;
      s.vy += (targetY - s.vy) * ease;

      // 个体摆动：每颗种子有自己的节奏，不是整体平移
      s.vx += Math.sin(t * s.swayFreq + s.phase) * 7 * dt;
      s.vy += Math.cos(t * s.swayFreq * 0.83 + s.phase) * 5 * dt;

      // 鼠标掠过时轻轻推开一点（风力给得小，这里也收着）
      if (ptr.power > 0.01) {
        var dx = s.x - ptr.x;
        var dy = s.y - ptr.y;
        var d2 = dx * dx + dy * dy;
        var R = 150;
        if (d2 < R * R) {
          var d = Math.sqrt(d2) || 1;
          var force = (1 - d / R) * ptr.power * 300;
          s.vx += (dx / d) * force * dt;
          s.vy += (dy / d) * force * dt;
        }
      }

      s.x += s.vx * dt;
      s.y += s.vy * dt;

      // 摇摆角度：伞盖始终大致朝上，只做小幅倾斜
      s.tilt = s.baseTilt + Math.sin(t * s.swayFreq * 0.9 + s.phase) * s.swayAmp;

      // 出界回绕
      if (s.x > w + 90) { resetSeed(s, true); s.x = -90; }
      else if (s.x < -90) { resetSeed(s, true); s.x = w + 90; }
      if (s.y > h + 90) { s.y = -90; s.x = Math.random() * w; }
      else if (s.y < -110) { s.y = h + 90; s.x = Math.random() * w; }
    }
  }

  /* ---------------- 渲染 ---------------- */
  function render() {
    ctx.clearRect(0, 0, state.w, state.h);

    for (var i = 0; i < state.seeds.length; i++) {
      var s = state.seeds[i];
      var sp = state.sprites[s.variant];
      if (!sp) continue;

      var box = sp.box;
      ctx.save();
      ctx.translate(s.x, s.y);
      ctx.rotate(s.tilt || 0);
      ctx.scale(s.dir * s.scale, s.scale);
      ctx.globalAlpha = 0.42 + s.scale * 0.58;   // 远处的淡一点，撑出层次
      ctx.drawImage(sp.canvas, -box / 2, -box / 2, box, box);
      ctx.restore();
    }
    ctx.globalAlpha = 1;
  }

  /* ---------------- 主循环 ---------------- */
  function loop(now) {
    if (!state.last) state.last = now;
    var dt = (now - state.last) / 1000;
    state.last = now;
    if (dt > 0.05) dt = 0.05;      // 切标签页回来时不要瞬移

    if (!state.paused) {
      state.t += dt;
      update(dt);
    }
    render();
    requestAnimationFrame(loop);
  }

  /* ---------------- 主题联动 ---------------- */
  function currentTheme() {
    return document.documentElement.getAttribute('data-theme') === 'light' ? 'light' : 'dark';
  }
  function syncTheme() {
    var next = currentTheme();
    if (next === state.theme && state.sprites.length) return;
    state.theme = next;
    buildSprites();
    if (state.reduced) render();
  }
  // 主题由点击 header 的按钮切换，只改 <html data-theme>；这里跟着重建贴图
  if (window.MutationObserver) {
    new MutationObserver(syncTheme).observe(document.documentElement, {
      attributes: true, attributeFilter: ['data-theme']
    });
  }

  /* ---------------- 指针扰动 ---------------- */
  function onPointerMove(e) {
    var ptr = state.pointer;
    var x = e.clientX;
    var y = e.clientY;

    if (ptr.lastX > -900) {
      var vx = x - ptr.lastX;
      var vy = y - ptr.lastY;
      ptr.power = Math.min(1.2, ptr.power + Math.sqrt(vx * vx + vy * vy) * 0.045);
    }
    ptr.x = x;
    ptr.y = y;
    ptr.lastX = x;
    ptr.lastY = y;
  }

  function onPointerLeave() {
    state.pointer.lastX = -999;
    state.pointer.lastY = -999;
  }

  window.addEventListener('resize', resize, { passive: true });
  window.addEventListener('pointermove', onPointerMove, { passive: true });
  window.addEventListener('pointerleave', onPointerLeave, { passive: true });

  document.addEventListener('visibilitychange', function () {
    if (document.hidden) state.last = 0;
  });

  /* ---------------- 启动 ---------------- */
  state.theme = currentTheme();
  state.reduced = window.matchMedia('(prefers-reduced-motion: reduce)').matches;

  resize();

  if (state.reduced) {
    // 用户开了「减少动态效果」：只画一帧静态的，不跑循环
    for (var i = 0; i < state.seeds.length; i++) {
      var s = state.seeds[i];
      s.x = Math.random() * state.w;
      s.y = Math.random() * state.h;
      s.tilt = s.baseTilt;
    }
    render();
  } else {
    requestAnimationFrame(loop);
  }
})();
