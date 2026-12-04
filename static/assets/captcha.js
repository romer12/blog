/**
 * 图形验证码客户端（可复用）：滑块拼图 + 文字点选。
 * 后端基于 poster-rust：GET /api/v1/captcha/challenge 返回
 *   { key, type: 'slider'|'click', image: dataURI, extra: {...} }
 * 用户完成交互后得到 answer：
 *   slider -> { Slider: <number> }            拼图块在背景图上的 x 位置
 *   click  -> { Click: [[x,y], [x,y], ...] }  按提示顺序点击的坐标
 * 调用 solution() 得到 { key, answer }，随业务请求提交做二次校验。
 */
(function (global) {
  'use strict';

  var CHALLENGE_URL = '/api/v1/captcha/challenge';

  function el(tag, cls, text) {
    var n = document.createElement(tag);
    if (cls) n.className = cls;
    if (text !== undefined && text !== null) n.textContent = text;
    return n;
  }

  function GraphCaptcha(form, options) {
    options = options || {};
    this.form = form || null;
    this.mount = options.mount || (form ? form.querySelector('[data-captcha-mount]') : null);
    this.hidden = options.hidden || (form ? form.querySelector('[data-captcha-solution]') : null);
    this.onChange = typeof options.onChange === 'function' ? options.onChange : function () {};
    this.key = '';
    this.type = '';
    this.answer = null;
    this.busy = false;
  }

  GraphCaptcha.prototype.solution = function () {
    if (!this.key || !this.answer) return null;
    var obj = {};
    obj[this.type === 'click' ? 'Click' : 'Slider'] = this.answer;
    var solution = { key: this.key, answer: obj };
    if (this.hidden) this.hidden.value = JSON.stringify(solution);
    return solution;
  };

  GraphCaptcha.prototype.clear = function () {
    this.key = '';
    this.answer = null;
    if (this.hidden) this.hidden.value = '';
    this.onChange(false);
  };

  GraphCaptcha.prototype.load = async function () {
    if (this.busy || !this.mount) return;
    var self = this;
    this.busy = true;
    this.clear();
    this.mount.innerHTML = '';
    var loading = el('button', 'captcha-loading', '验证码加载中…');
    loading.type = 'button';
    loading.disabled = true;
    this.mount.appendChild(loading);
    try {
      var resp = await fetch(CHALLENGE_URL, { credentials: 'same-origin', cache: 'no-store' });
      var data = await resp.json();
      if (!data || data.code !== 0 || !data.data) throw new Error('获取验证码失败');
      var c = data.data;
      self.key = c.key;
      self.type = c.type;
      self.mount.innerHTML = '';
      if (c.type === 'click') self._renderClick(c);
      else self._renderSlider(c);
    } catch (e) {
      self.mount.innerHTML = '';
      var retry = el('button', 'captcha-loading captcha-error', '加载失败，点击重试');
      retry.type = 'button';
      retry.addEventListener('click', function () { self.load(); });
      self.mount.appendChild(retry);
    } finally {
      self.busy = false;
    }
  };

  // ---------- 滑块拼图 ----------
  GraphCaptcha.prototype._renderSlider = function (c) {
    var self = this;
    var box = el('div', 'captcha-slider');
    var stage = el('div', 'captcha-slider-stage');
    var bg = new Image();
    bg.className = 'captcha-slider-bg';
    bg.alt = '滑块验证码';
    bg.draggable = false;
    bg.src = c.image;
    stage.appendChild(bg);
    var piece = new Image();
    piece.className = 'captcha-slider-piece';
    piece.alt = '';
    piece.draggable = false;
    piece.src = (c.extra && c.extra.puzzle) || '';
    var pw = (c.extra && c.extra.puzzle_w) || 50;
    var ph = (c.extra && c.extra.puzzle_h) || 50;
    // 缺口在原图上的纵坐标：后端从背景图反推后随 extra 下发，
    // 拿到就把拼图块摆到缺口所在的高度，拿不到才退回左上角
    var gapY = (c.extra && typeof c.extra.puzzle_y === 'number') ? c.extra.puzzle_y : 0;
    stage.appendChild(piece);

    var track = el('div', 'captcha-track');
    var fill = el('div', 'captcha-track-fill');
    var thumb = el('button', 'captcha-track-thumb', '›');
    thumb.type = 'button';
    thumb.setAttribute('aria-label', '拖动滑块完成验证');
    track.appendChild(fill);
    track.appendChild(thumb);

    var hint = el('div', 'captcha-hint', '拖动滑块，使拼图对齐缺口');
    var tools = el('div', 'captcha-tools');
    var refresh = el('button', 'captcha-refresh', '↻ 换一张');
    refresh.type = 'button';
    refresh.addEventListener('click', function () { self.load(); });
    tools.appendChild(refresh);

    box.appendChild(stage);
    box.appendChild(track);
    box.appendChild(hint);
    box.appendChild(tools);
    self.mount.appendChild(box);

    var dragging = false;
    var startX = 0;
    var curX = 0;
    var maxX = 0;

    var scale = 1; // 显示像素 / 原始像素
    function place(x) {
      piece.style.left = x + 'px';
      thumb.style.left = x + 'px';
      fill.style.width = x + 'px';
    }
    function maxDrag() {
      var stageW = stage.clientWidth || bg.clientWidth || 300;
      // 用拼图块实际显示宽度：jigsaw 轮廓外扩后比 puzzle_w 宽，按 puzzle_w 算会短一截
      var pieceW = piece.offsetWidth || pw * scale;
      return Math.max(1, stageW - pieceW);
    }
    function onMove(clientX) {
      var x = clientX - startX;
      if (x < 0) x = 0;
      if (x > maxX) x = maxX;
      curX = x;
      place(x);
    }
    function onUp() {
      if (!dragging) return;
      dragging = false;
      window.removeEventListener('pointermove', onPointerMove);
      window.removeEventListener('pointerup', onUp);
      thumb.classList.remove('dragging');
      // poster 答案 x 是拼图块左上角在原始图上的位置；换算回原始像素（±4px 容差）
      var answerX = curX / (scale || 1);
      self.answer = Math.round(answerX * 100) / 100;
      self.solution();
      self.onChange(true);
      hint.textContent = curX > 0 ? '已记录，可提交' : '请拖动滑块完成验证';
    }
    function onPointerMove(e) { if (dragging) onMove(e.clientX); }

    thumb.addEventListener('pointerdown', function (e) {
      dragging = true;
      startX = e.clientX - curX;
      maxX = maxDrag();
      thumb.classList.add('dragging');
      window.addEventListener('pointermove', onPointerMove);
      window.addEventListener('pointerup', onUp);
      e.preventDefault();
    });

    bg.onload = function () {
      var displayW = stage.clientWidth || bg.clientWidth || 300;
      var naturalW = bg.naturalWidth || displayW;
      scale = naturalW > 0 ? displayW / naturalW : 1;
      // 尺寸按图片原始像素换算：square 就是 puzzle_w × puzzle_h，
      // jigsaw 多出左右/上下各一个凸起半径，直接用 naturalWidth 才对得上缺口
      piece.style.width = (piece.naturalWidth || pw) * scale + 'px';
      piece.style.height = (piece.naturalHeight || ph) * scale + 'px';
      piece.style.top = (gapY * scale) + 'px';
      maxX = maxDrag();
      place(0);
    };
    if (bg.complete) bg.onload();
  };

  // ---------- 文字点选 ----------
  GraphCaptcha.prototype._renderClick = function (c) {
    var self = this;
    var texts = (c.extra && c.extra.texts) || [];
    var ordered = texts.slice().sort(function (a, b) { return (a.order || 0) - (b.order || 0); });
    var want = ordered.map(function (t) { return t.text; });
    var points = [];

    var box = el('div', 'captcha-click');
    var stage = el('div', 'captcha-click-stage');
    var img = new Image();
    img.className = 'captcha-click-img';
    img.alt = '点选验证码';
    img.draggable = false;
    img.src = c.image;
    stage.appendChild(img);

    var hint = el('div', 'captcha-hint');
    var tools = el('div', 'captcha-tools');
    var refresh = el('button', 'captcha-refresh', '↻ 换一张');
    refresh.type = 'button';
    refresh.addEventListener('click', function () { self.load(); });
    tools.appendChild(refresh);

    box.appendChild(stage);
    box.appendChild(hint);
    box.appendChild(tools);
    self.mount.appendChild(box);

    function renderHint() {
      if (points.length >= want.length) {
        hint.textContent = '已选完，可提交';
      } else {
        hint.innerHTML = '请依次点击：<b>' + want[points.length] + '</b>（第 ' + (points.length + 1) + '/' + want.length + ' 个）';
      }
    }
    renderHint();

    img.addEventListener('click', function (e) {
      if (points.length >= want.length) return;
      var rect = img.getBoundingClientRect();
      var naturalW = img.naturalWidth || rect.width;
      var naturalH = img.naturalHeight || rect.height;
      var x = (e.clientX - rect.left) * (naturalW / (rect.width || 1));
      var y = (e.clientY - rect.top) * (naturalH / (rect.height || 1));
      var dot = el('span', 'captcha-click-dot', String(points.length + 1));
      dot.style.left = (e.clientX - rect.left) + 'px';
      dot.style.top = (e.clientY - rect.top) + 'px';
      stage.appendChild(dot);
      points.push([Math.round(x), Math.round(y)]);
      self.answer = points.slice();
      self.solution();
      self.onChange(points.length >= want.length);
      renderHint();
    });
  };

  global.GraphicCaptcha = GraphCaptcha;
})(window);
