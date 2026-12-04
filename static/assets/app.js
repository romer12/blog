// BlogMe SSR 版交互增强：主题、代码块复制、目录高亮、评论/点赞/阅读量上报、认证。
// 首屏内容全部由服务端渲染；这里只做无框架交互，登录态以服务端输出为准。
(function () {
  'use strict';

  // 回到顶部
  const toTop = document.getElementById('backToTop');
  if (toTop) {
    if (document.getElementById('mobileTocBtn')) toTop.classList.add('with-toc');
    let topTicking = false;
    function updateToTop() {
      toTop.classList.toggle('show', window.pageYOffset > 320);
      topTicking = false;
    }
    window.addEventListener('scroll', function () {
      if (!topTicking) { topTicking = true; requestAnimationFrame(updateToTop); }
    }, { passive: true });
    updateToTop();
    toTop.addEventListener('click', function () { window.scrollTo({ top: 0, behavior: 'smooth' }); });
  }

  // 详情页 header 标题联动
  const headerEl = document.querySelector('.site-header');
  const postTitleEl = document.querySelector('.post-title');
  const headerTitle = document.getElementById('headerTitle');
  if (headerEl && postTitleEl && headerTitle) {
    const titleText = headerTitle.querySelector('.header-title-text');
    function measureTitle() {
      headerTitle.classList.remove('scrolling');
      const overflow = titleText.offsetWidth - headerTitle.clientWidth;
      if (overflow > 0) {
        titleText.style.setProperty('--marquee-dist', '-' + overflow + 'px');
        titleText.style.setProperty('--marquee-dur', Math.max(6, overflow / 30 + 4) + 's');
        headerTitle.classList.add('scrolling');
      }
    }
    let metaTicking = false;
    function updateHeaderMeta() {
      const show = postTitleEl.getBoundingClientRect().bottom < headerEl.offsetHeight;
      if (show !== headerEl.classList.contains('show-post-meta')) {
        headerEl.classList.toggle('show-post-meta', show);
        if (show) measureTitle();
      }
      metaTicking = false;
    }
    window.addEventListener('scroll', function () {
      if (!metaTicking) { metaTicking = true; requestAnimationFrame(updateHeaderMeta); }
    }, { passive: true });
    window.addEventListener('resize', measureTitle);
    updateHeaderMeta();
  }

  function safeRedirect(value) {
    return value && value.charAt(0) === '/' && value.charAt(1) !== '/' && value.indexOf('\\') === -1
      ? value : '/';
  }

  function redirectParam() {
    return new URLSearchParams(location.search).get('redirect') || '';
  }

  async function logout() {
    if (!window.BlogAPI) return;
    await window.BlogAPI.logout();
    location.href = '/';
  }

  // 头像下拉：hover 展开（CSS），触屏点击切换
  const userMenu = document.getElementById('userMenu');
  if (userMenu) {
    const avatarBtn = document.getElementById('userAvatar');
    if (avatarBtn) avatarBtn.addEventListener('click', function (e) {
      e.stopPropagation();
      userMenu.classList.toggle('open');
    });
    document.addEventListener('click', function (e) {
      if (!userMenu.contains(e.target)) userMenu.classList.remove('open');
    });
    const menuLogout = userMenu.querySelector('[data-logout-menu]');
    if (menuLogout) menuLogout.addEventListener('click', logout);
  }

  // 评论表单：emoji 面板 + 真实 API 提交
  document.querySelectorAll('[data-comment-form]').forEach(function (form) {
    const textarea = form.querySelector('[data-cf-content]');
    const tip = form.querySelector('[data-cf-tip]');
    const panel = form.querySelector('[data-emoji-panel]');
    const toggle = form.querySelector('[data-emoji-toggle]');
    const submit = form.querySelector('[data-cf-submit]');
    const section = form.closest('[data-comments-section]');
    const slug = section ? section.getAttribute('data-slug') : '';

    // 回复模式：点击某条评论的"回复"后，表单携带 parent_id 提交
    let replyId = '';
    const replyBar = form.querySelector('[data-replying-bar]');
    const replyNameEl = form.querySelector('[data-replying-name]');
    function setReply(id, name) {
      replyId = id || '';
      if (replyBar) {
        replyBar.hidden = !replyId;
        if (replyNameEl) replyNameEl.textContent = name || '';
      }
    }
    document.querySelectorAll('[data-reply-id]').forEach(function (btn) {
      btn.addEventListener('click', function () {
        setReply(btn.getAttribute('data-reply-id'), btn.getAttribute('data-reply-name'));
        (replyBar || form).scrollIntoView({ behavior: 'smooth', block: 'center' });
        if (textarea) textarea.focus();
      });
    });
    const replyCancel = form.querySelector('[data-reply-cancel]');
    if (replyCancel) replyCancel.addEventListener('click', function () { setReply('', ''); });

    if (toggle && panel) {
      toggle.addEventListener('click', function (e) {
        e.stopPropagation();
        panel.hidden = !panel.hidden;
      });
      panel.querySelectorAll('[data-emoji]').forEach(function (item) {
        item.addEventListener('click', function () {
          if (!textarea) return;
          const emoji = item.getAttribute('data-emoji');
          const start = textarea.selectionStart != null ? textarea.selectionStart : textarea.value.length;
          const end = textarea.selectionEnd != null ? textarea.selectionEnd : textarea.value.length;
          textarea.value = textarea.value.slice(0, start) + emoji + textarea.value.slice(end);
          const pos = start + emoji.length;
          textarea.focus();
          textarea.setSelectionRange(pos, pos);
        });
      });
      document.addEventListener('click', function (e) {
        if (!panel.hidden && !panel.contains(e.target) && e.target !== toggle) panel.hidden = true;
      });
    }

    const logoutBtn = form.querySelector('[data-logout]');
    if (logoutBtn) logoutBtn.addEventListener('click', logout);

    function showTip(msg, type) {
      if (!tip) return;
      tip.textContent = msg;
      tip.className = 'comment-form-tip' + (type ? ' ' + type : '');
    }

    if (submit) submit.addEventListener('click', async function () {
      const content = textarea ? textarea.value.trim() : '';
      if (!content) { showTip('请输入评论内容', 'error'); if (textarea) textarea.focus(); return; }
      submit.disabled = true;
      const payload = { content: content };
      if (replyId) payload.parent_id = replyId;
      const guestFields = form.querySelector('[data-guest-fields]');
      if (!guestFields || !guestFields.hidden) {
        const nameInput = form.querySelector('[data-cf-name]');
        const emailInput = form.querySelector('[data-cf-email]');
        const siteInput = form.querySelector('[data-cf-site]');
        const name = nameInput ? nameInput.value.trim() : '';
        const email = emailInput ? emailInput.value.trim() : '';
        if (!name || !email) { showTip('请填写昵称和邮箱', 'error'); submit.disabled = false; return; }
        if (!/^[^\s@]+@[^\s@]+\.[^\s@]+$/.test(email)) { showTip('邮箱格式不正确', 'error'); submit.disabled = false; return; }
        payload.nickname = name;
        payload.email = email;
        payload.website = siteInput ? siteInput.value.trim() : '';
      }
      const result = await window.BlogAPI.postComment(slug, payload);
      submit.disabled = false;
      if (!result) { showTip(window.BlogAPI.getLastError() || '发表失败', 'error'); return; }
      if (textarea) textarea.value = '';
      if (panel) panel.hidden = true;
      setReply('', '');
      location.reload(); // SSR 刷新后拿到最新评论与计数
    });
  });

  // 留言墙：关于页留言表单
  document.querySelectorAll('[data-message-form]').forEach(function (form) {
    const content = form.querySelector('[data-message-content]');
    const tip = form.querySelector('[data-message-tip]');
    const submit = form.querySelector('[data-message-submit]');
    const logoutBtn = form.querySelector('[data-logout]');
    if (logoutBtn) logoutBtn.addEventListener('click', logout);
    function showTip(msg, type) {
      if (!tip) return;
      tip.textContent = msg;
      tip.className = 'comment-form-tip' + (type ? ' ' + type : '');
    }
    if (submit) submit.addEventListener('click', async function () {
      const text = content ? content.value.trim() : '';
      if (!text) { showTip('请输入留言内容', 'error'); if (content) content.focus(); return; }
      const payload = { content: text };
      const guest = form.querySelector('[data-message-guest]');
      if (guest && !guest.hidden) {
        const nameEl = form.querySelector('[data-message-name]');
        const emailEl = form.querySelector('[data-message-email]');
        const name = nameEl ? nameEl.value.trim() : '';
        const email = emailEl ? emailEl.value.trim() : '';
        if (!name || !email) { showTip('请填写昵称和邮箱', 'error'); return; }
        if (!/^[^\s@]+@[^\s@]+\.[^\s@]+$/.test(email)) { showTip('邮箱格式不正确', 'error'); return; }
        payload.nickname = name;
        payload.email = email;
      }
      submit.disabled = true;
      const result = await window.BlogAPI.submitMessage(payload);
      submit.disabled = false;
      if (!result) { showTip(window.BlogAPI.getLastError() || '留言失败', 'error'); return; }
      if (content) content.value = '';
      location.reload(); // SSR 刷新后拿到最新留言
    });
  });

  // 评论点赞
  document.querySelectorAll('.like-btn[data-id]').forEach(function (btn) {
    btn.addEventListener('click', async function () {
      const count = btn.querySelector('.like-count');
      const result = await window.BlogAPI.likeComment(btn.getAttribute('data-id'));
      if (!result) return;
      btn.classList.add('liked');
      if (count) count.textContent = String(result.likes);
      const heart = btn.querySelector('.heart');
      if (heart) heart.textContent = '♥';
      btn.style.color = '#e11d48';
    });
  });

  // 文章分享：链接在运行时拼，换域名 / 换端口都不用重建页面
  const shareBar = document.querySelector('[data-share-bar]');
  if (shareBar) {
    const shareUrl = location.href;
    const titleEl = document.querySelector('.post-title');
    const shareTitle = shareBar.getAttribute('data-share-title')
      || (titleEl ? titleEl.textContent.trim() : document.title);

    const weiboLink = shareBar.querySelector('[data-share-weibo]');
    const xLink = shareBar.querySelector('[data-share-x]');
    const copyBtn = shareBar.querySelector('[data-share-copy]');
    const nativeBtn = shareBar.querySelector('[data-share-native]');

    if (weiboLink) {
      weiboLink.href = 'https://service.weibo.com/share/share.php?url=' + encodeURIComponent(shareUrl)
        + '&title=' + encodeURIComponent(shareTitle);
    }
    if (xLink) {
      xLink.href = 'https://twitter.com/intent/tweet?url=' + encodeURIComponent(shareUrl)
        + '&text=' + encodeURIComponent(shareTitle);
    }

    // 支持 Web Share API 的设备（主要是手机）多给一个「系统分享」
    if (nativeBtn && navigator.share) {
      nativeBtn.hidden = false;
      nativeBtn.addEventListener('click', function () {
        navigator.share({ title: shareTitle, url: shareUrl }).catch(function () {});
      });
    }

    if (copyBtn) {
      const label = copyBtn.querySelector('span');
      let timer = 0;
      const done = function () {
        copyBtn.classList.add('copied');
        if (label) label.textContent = '已复制';
        clearTimeout(timer);
        timer = setTimeout(function () {
          copyBtn.classList.remove('copied');
          if (label) label.textContent = '复制链接';
        }, 1800);
      };
      // 非安全上下文（http / 内网 IP）下 clipboard 不可用，退回 execCommand
      const fallback = function () {
        const ta = document.createElement('textarea');
        ta.value = shareUrl;
        ta.setAttribute('readonly', '');
        ta.style.position = 'fixed';
        ta.style.top = '-1000px';
        ta.style.opacity = '0';
        document.body.appendChild(ta);
        ta.select();
        try { document.execCommand('copy'); done(); } catch (e) {}
        document.body.removeChild(ta);
      };
      copyBtn.addEventListener('click', function () {
        if (navigator.clipboard && navigator.clipboard.writeText) {
          navigator.clipboard.writeText(shareUrl).then(done).catch(fallback);
        } else {
          fallback();
        }
      });
    }
  }

  // 阅读量：页面加载后上报，SSR 渲染阶段不污染数据
  const commentSection = document.querySelector('[data-comments-section][data-slug]');
  if (commentSection && window.BlogAPI) {
    window.BlogAPI.recordView(commentSection.getAttribute('data-slug'));
  }

  // 密码显隐
  document.querySelectorAll('[data-pwd-toggle]').forEach(function (btn) {
    btn.addEventListener('click', function () {
      const input = btn.parentElement.querySelector('input');
      const show = input.type === 'password';
      input.type = show ? 'text' : 'password';
      btn.classList.toggle('on', show);
      btn.setAttribute('aria-label', show ? '隐藏密码' : '显示密码');
    });
  });

  // 登录 / 注册：调真实 API（图形验证码随请求提交做二次校验）
  document.querySelectorAll('[data-auth-form]').forEach(function (form) {
    const captchaEnabled = form.getAttribute('data-captcha-enabled') === 'true';
    const captcha = captchaEnabled && window.GraphicCaptcha ? new window.GraphicCaptcha(form) : null;
    if (captcha) captcha.load();

    form.addEventListener('submit', async function (e) {
      e.preventDefault();
      const mode = form.getAttribute('data-mode');
      const errEl = form.querySelector('[data-auth-error]');
      function fail(msg, resetCaptcha) {
        if (errEl) { errEl.textContent = msg; errEl.hidden = false; }
        const b = form.querySelector('[type="submit"]');
        if (b) b.disabled = false;
        if (resetCaptcha && captcha) captcha.load();
      }
      if (errEl) errEl.hidden = true;
      const btn = form.querySelector('[type="submit"]');
      if (btn) btn.disabled = true;

      let solution = null;
      if (captcha) {
        solution = captcha.solution();
        if (!solution) return fail('请先完成图形验证码', false);
      }

      let result;
      if (mode === 'register') {
        const nickname = form.querySelector('[data-auth-name]').value.trim();
        const email = form.querySelector('[data-auth-email]').value.trim();
        const password = form.querySelector('[data-auth-password]').value;
        const password2 = form.querySelector('[data-auth-password2]').value;
        if (!nickname || !email || !password) return fail('请填写完整信息', false);
        if (!/^[^\s@]+@[^\s@]+\.[^\s@]+$/.test(email)) return fail('邮箱格式不正确', false);
        if (password.length < 6) return fail('密码至少 6 位', false);
        if (password !== password2) return fail('两次密码不一致', false);
        result = await window.BlogAPI.register({
          nickname: nickname, email: email, password: password, captcha: solution
        });
      } else {
        const account = form.querySelector('[data-auth-account]').value.trim();
        const password = form.querySelector('[data-auth-password]').value;
        if (!account || !password) return fail('请填写账号和密码', false);
        result = await window.BlogAPI.login({ account: account, password: password, captcha: solution });
      }
      if (btn) btn.disabled = false;
      if (!result) return fail(window.BlogAPI.getLastError() || '请求失败', true);
      location.href = safeRedirect(redirectParam());
    });
  });

  // 个人资料编辑：保存 + Markdown 预览
  document.querySelectorAll('[data-profile-form]').forEach(function (form) {
    const statusEl = form.querySelector('[data-profile-status]');
    const submitBtn = form.querySelector('[data-profile-submit]');
    const previewBtn = form.querySelector('[data-profile-preview]');
    const previewBox = form.querySelector('[data-profile-preview-box]');
    const field = function (name) {
      const el = form.querySelector('[data-profile-' + name + ']');
      return el ? el.value : '';
    };
    function status(msg, ok) {
      if (!statusEl) return;
      statusEl.textContent = msg;
      statusEl.hidden = false;
      statusEl.classList.toggle('ok', !!ok);
      statusEl.classList.toggle('err', !ok);
    }
    if (previewBtn) previewBtn.addEventListener('click', async function () {
      const result = await window.BlogAPI.previewMarkdown(field('about'));
      if (!result) { status(window.BlogAPI.getLastError() || '预览失败', false); return; }
      if (previewBox) {
        previewBox.innerHTML = result.html || '';
        previewBox.hidden = false;
      }
      status('已生成预览（仅预览，未保存）。', true);
    });
    form.addEventListener('submit', async function (e) {
      e.preventDefault();
      const payload = {
        nickname: field('nickname').trim(),
        contact: field('contact').trim(),
        githubUrl: field('github').trim(),
        aboutContent: field('about')
      };
      if (!payload.nickname) { status('请填写显示昵称', false); return; }
      if (submitBtn) submitBtn.disabled = true;
      status('正在保存…', true);
      const result = await window.BlogAPI.saveProfile(payload);
      if (submitBtn) submitBtn.disabled = false;
      if (!result) { status(window.BlogAPI.getLastError() || '保存失败', false); return; }
      status('已保存，「关于」页面与作者卡片已同步更新。', true);
    });
  });

  // 首页文章列表：仅标题/缩略图跳详情，另有游标分页懒加载
  initPostList();

  // 主题：默认暗色（不再跟随系统），用户手动切换后记住选择
  const saved = localStorage.getItem('blogme-theme');
  document.documentElement.setAttribute('data-theme', saved === 'light' ? 'light' : 'dark');
  const themeBtn = document.querySelector('.theme-toggle');
  if (themeBtn) themeBtn.addEventListener('click', function () {
    const dark = document.documentElement.getAttribute('data-theme') === 'dark';
    document.documentElement.setAttribute('data-theme', dark ? 'light' : 'dark');
    localStorage.setItem('blogme-theme', dark ? 'light' : 'dark');
  });

  // 代码块：语言标签 + 复制按钮
  document.querySelectorAll('.code-block').forEach(function (block) {
    const lang = block.getAttribute('data-language') || 'text';
    const label = document.createElement('span');
    label.className = 'lang-label';
    label.textContent = lang;
    block.appendChild(label);

    const btn = document.createElement('button');
    btn.className = 'copy-btn';
    btn.type = 'button';
    btn.textContent = '复制';
    btn.addEventListener('click', function () {
      const code = block.querySelector('code');
      const text = code ? code.innerText : '';
      const done = function () {
        btn.textContent = '已复制';
        btn.classList.add('done');
        setTimeout(function () { btn.textContent = '复制'; btn.classList.remove('done'); }, 1600);
      };
      function fallback() {
        const ta = document.createElement('textarea');
        ta.value = text;
        document.body.appendChild(ta);
        ta.select();
        try { document.execCommand('copy'); done(); } catch (e) {}
        document.body.removeChild(ta);
      }
      if (navigator.clipboard && navigator.clipboard.writeText) {
        navigator.clipboard.writeText(text).then(done).catch(fallback);
      } else fallback();
    });
    block.appendChild(btn);
  });

  // 移动端导航
  const menuToggle = document.querySelector('.menu-toggle');
  const siteNav = document.getElementById('siteNav');
  if (menuToggle && siteNav) {
    menuToggle.addEventListener('click', function () {
      const open = siteNav.classList.toggle('open');
      menuToggle.classList.toggle('open', open);
      menuToggle.setAttribute('aria-expanded', open ? 'true' : 'false');
    });
    siteNav.addEventListener('click', function (e) {
      if (e.target.closest('.nav-link')) {
        siteNav.classList.remove('open');
        menuToggle.classList.remove('open');
        menuToggle.setAttribute('aria-expanded', 'false');
      }
    });
  }

  // 目录高亮（circuit 变体）：SVG 折线 mask + IntersectionObserver
  // 实现说明见 TOC-HIGHLIGHT.md：几何交给一条折线，状态交给两个 CSS 变量。
  (function initToc() {
    const tocLinks = Array.prototype.slice.call(document.querySelectorAll('.toc-content a[data-target]'));
    if (!tocLinks.length) return;
    const containers = Array.prototype.slice.call(document.querySelectorAll('.toc-content'));
    if (!containers.length) return;

    // 标题去重（同 id 只保留首次出现），并记录层级
    const entries = [];
    const seen = {};
    tocLinks.forEach(function (a) {
      const id = a.getAttribute('data-target');
      const el = document.getElementById(id);
      if (!el || seen[id]) return;
      seen[id] = true;
      const li = a.parentElement;
      const raw = (li && (li.getAttribute('data-level') || (li.className.match(/toc-level-(\d)/) || [])[1])) || '2';
      entries.push({ id: id, el: el, level: parseInt(raw, 10) || 2 });
    });
    if (!entries.length) return;

    // 坐标系统：与 CSS 同一组变量，样式改一行几何自动跟随
    const cs = getComputedStyle(containers[0]);
    const linkH = parseFloat(cs.getPropertyValue('--toc-link-h')) || 28;
    const railBase = parseFloat(cs.getPropertyValue('--toc-rail-base')) || 8;
    const railStep = parseFloat(cs.getPropertyValue('--toc-rail-step')) || 10;
    const railOf = function (level) { return railBase + Math.max(0, level - 2) * railStep; };

    // 生成阶梯折线：换轨处行首 6px 斜切，换轨前收笔 6px
    const height = entries.length * linkH;
    let maxRail = railBase;
    entries.forEach(function (e) { maxRail = Math.max(maxRail, railOf(e.level)); });
    const width = Math.ceil(maxRail + 2);
    const elbow = Math.min(6, linkH / 4);
    let d = '';
    let currentX = null;
    entries.forEach(function (item, i) {
      const x = railOf(item.level);
      const y = i * linkH;
      if (currentX === null) { d += 'M' + x + ' ' + y; currentX = x; }
      if (x !== currentX) { d += ' L' + x + ' ' + (y + elbow); currentX = x; }
      const next = entries[i + 1];
      const shorten = next && next.level !== item.level ? elbow : 0;
      d += ' L' + currentX + ' ' + (y + linkH - shorten);
    });

    // 折线进 mask：线和色块共用，拐弯处天然贴合
    const svg = "<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 " + width + ' ' + height + "'>" +
      "<path d='" + d + "' stroke='black' stroke-width='1' fill='none'/></svg>";
    const maskUrl = 'url("data:image/svg+xml,' + encodeURIComponent(svg) + '")';
    containers.forEach(function (c) {
      const ind = c.querySelector('.toc-indicator');
      if (!ind) return;
      ind.style.width = width + 'px';
      ind.style.height = height + 'px';
      ind.style.maskImage = maskUrl;
      ind.style.webkitMaskImage = maskUrl;
    });

    const visible = {};
    let visibleCount = 0;
    let lastIndex = -1;
    let lastCount = -1;

    function atBottom() {
      return window.innerHeight + window.scrollY >= document.documentElement.scrollHeight - 4;
    }

    // 向上探测真正的滚动容器（桌面是目录卡，移动端是弹窗内的目录）
    function scrollParentOf(el) {
      let node = el;
      while (node && node !== document.body) {
        const s = getComputedStyle(node);
        if ((s.overflowY === 'auto' || s.overflowY === 'scroll') && node.scrollHeight > node.clientHeight) return node;
        node = node.parentElement;
      }
      return null;
    }

    // 把整段高亮滚进可视区中央（只判断首项会漏掉底部几行）
    function centerOn(container) {
      const scroller = scrollParentOf(container);
      if (!scroller) return;
      const actives = container.querySelectorAll('a.is-active');
      if (!actives.length) return;
      const fRect = actives[0].getBoundingClientRect();
      const lRect = actives[actives.length - 1].getBoundingClientRect();
      const cRect = scroller.getBoundingClientRect();
      if (fRect.top >= cRect.top && lRect.bottom <= cRect.bottom) return;
      const blockTop = (fRect.top - cRect.top) + scroller.scrollTop;
      const blockHeight = lRect.bottom - fRect.top;
      scroller.scrollTo({ top: blockTop - scroller.clientHeight / 2 + blockHeight / 2, behavior: 'smooth' });
    }

    // 高亮段 = 起始索引 × 行高，长度 = 可见条目数 × 行高
    function apply(ids) {
      let index = -1;
      for (let i = 0; i < entries.length; i++) {
        if (ids.indexOf(entries[i].id) !== -1) { index = i; break; }
      }
      if (index < 0) return;
      tocLinks.forEach(function (a) {
        a.classList.toggle('is-active', ids.indexOf(a.getAttribute('data-target')) !== -1);
      });
      containers.forEach(function (c) {
        const ind = c.querySelector('.toc-indicator');
        if (!ind) return;
        ind.classList.add('is-ready');
        ind.style.setProperty('--indicator-position', (index * linkH) + 'px');
        ind.style.setProperty('--indicator-size', (ids.length * linkH) + 'px');
      });
      if (index !== lastIndex || ids.length !== lastCount) {
        lastIndex = index;
        lastCount = ids.length;
        containers.forEach(centerOn);
      }
    }

    const observer = new IntersectionObserver(function (batch) {
      let changed = false;
      batch.forEach(function (entry) {
        const id = entry.target.id;
        if (entry.isIntersecting) {
          if (!visible[id]) { visible[id] = true; visibleCount++; changed = true; }
        } else if (visible[id]) {
          delete visible[id];
          visibleCount--;
          changed = true;
        }
      });
      if (!changed) return;
      if (atBottom()) { apply([entries[entries.length - 1].id]); return; }
      if (!visibleCount) return;
      apply(Object.keys(visible));
    });
    entries.forEach(function (e) { observer.observe(e.el); });

    // 首屏/字体/尺寸变化后的兜底重算，保证任何时候都有正确答案
    function sync() {
      const vh = window.innerHeight;
      if (atBottom()) { apply([entries[entries.length - 1].id]); return; }
      const ids = [];
      entries.forEach(function (e) {
        const r = e.el.getBoundingClientRect();
        if (r.top < vh && r.bottom > 0) ids.push(e.id);
      });
      if (ids.length) apply(ids);
    }

    window.blogTocUpdate = function () {
      sync();
      containers.forEach(centerOn);
    };
    requestAnimationFrame(sync);
    window.addEventListener('load', sync);
    if (document.fonts && document.fonts.ready) document.fonts.ready.then(sync);
    let resizeTimer = null;
    window.addEventListener('resize', function () {
      clearTimeout(resizeTimer);
      resizeTimer = setTimeout(sync, 120);
    });
  })();

  // 移动端目录弹窗
  const tocBtn = document.getElementById('mobileTocBtn');
  const tocModal = document.getElementById('mobileTocModal');
  const tocClose = document.getElementById('mobileTocClose');
  if (tocBtn && tocModal) {
    function closeTOC() { tocModal.classList.remove('active'); document.body.style.overflow = ''; }
    tocBtn.addEventListener('click', function () {
      tocModal.classList.add('active');
      if (window.blogTocUpdate) window.blogTocUpdate();
      document.body.style.overflow = 'hidden';
    });
    if (tocClose) tocClose.addEventListener('click', closeTOC);
    tocModal.addEventListener('click', function (e) {
      if (e.target === tocModal || e.target.closest('.toc-content a')) closeTOC();
    });
    document.addEventListener('keydown', function (e) { if (e.key === 'Escape') closeTOC(); });
  }

  // 首页搜索：即时过滤当前页；回车 / 按钮走服务端搜索（可跨页）
  const searchInput = document.getElementById('siteSearchInput');
  const searchBtn = document.getElementById('siteSearchBtn');
  const searchTip = document.getElementById('searchTip');
  const postCards = Array.prototype.slice.call(document.querySelectorAll('.post-list .post-card'));
  if (searchInput && searchBtn && postCards.length) {
    const countLabel = document.querySelector('.section-head span');
    function runSearch() {
      const q = searchInput.value.trim().toLowerCase();
      let shown = 0;
      postCards.forEach(function (card) {
        const match = !q || card.textContent.toLowerCase().indexOf(q) !== -1;
        card.style.display = match ? '' : 'none';
        if (match) shown++;
      });
      if (countLabel) countLabel.textContent = q ? ('找到 ' + shown + ' 篇') : ('共 ' + postCards.length + ' 篇');
      if (searchTip) {
        searchTip.hidden = !q;
        searchTip.textContent = q ? (shown ? ('找到 ' + shown + ' 篇匹配文章') : '没有找到匹配的文章') : '';
      }
    }
    function serverSearch() {
      const q = searchInput.value.trim();
      location.href = q ? ('/?q=' + encodeURIComponent(q)) : '/';
    }
    searchBtn.addEventListener('click', serverSearch);
    searchInput.addEventListener('keydown', function (e) { if (e.key === 'Enter') serverSearch(); });
    searchInput.addEventListener('input', function () { if (!searchInput.value.trim()) runSearch(); });
  }

  // 文章列表：游标懒加载（标题与缩略图是普通链接，卡片本身不再整块可点）
  function initPostList() {
    const list = document.querySelector('[data-post-list]');
    if (!list) return;

    // 懒加载：用户滚动使哨兵真正进入视口后才按游标取下一页（服务端渲染好的卡片 HTML 直接追加）
    const loader = document.querySelector('[data-post-loader]');
    const endEl = document.querySelector('[data-list-end]');
    if (!loader || list.dataset.hasMore !== 'true') {
      if (endEl && list.children.length) endEl.hidden = false;
      return;
    }
    if (!window.BlogAPI || typeof window.BlogAPI.postsPage !== 'function') return;
    let cursor = list.dataset.cursor || '';
    const q = list.dataset.q || '';
    let loading = false;
    // 进页面时哨兵可能已在视口内（首屏不满一屏时），必须等用户实际滚动过才允许预取
    let userScrolled = false;
    const markScrolled = function () {
      if (window.scrollY > 0) { userScrolled = true; window.removeEventListener('scroll', markScrolled); }
    };
    window.addEventListener('scroll', markScrolled, { passive: true });
    const io = new IntersectionObserver(function (entries) {
      if (!userScrolled || loading || !entries.some(function (en) { return en.isIntersecting; })) return;
      loading = true;
      loader.hidden = false;
      window.BlogAPI.postsPage(cursor, q).then(function (data) {
        // BlogAPI.get 返回的是解包后的 data 本体（非 {code,data} 信封）
        if (data && data.html) {
          list.insertAdjacentHTML('beforeend', data.html);
          cursor = (data.nextCursor || '') + '';
          if (data.hasMore && cursor) { loading = false; return; }
        }
        loader.hidden = true;
        io.disconnect();
        if (endEl && list.children.length) endEl.hidden = false;
      }).catch(function () {
        loader.hidden = true;
        io.disconnect();
        loading = false;
      });
    }, { rootMargin: '0px' });
    io.observe(loader);
  }
})();
