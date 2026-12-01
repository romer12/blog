// 写文章 / 文章管理。数据通过 /api/v1/me/posts 持久化到 SQLite，首屏由 SSR 渲染。
(function () {
  'use strict';

  var page = document.querySelector('[data-page]');
  if (!page) return;
  var kind = page.getAttribute('data-page');
  if (kind === 'view') return; // 预览页正文由服务端渲染，无需脚本

  function esc(s) {
    return String(s).replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;').replace(/"/g, '&quot;');
  }
  function $(sel, root) { return (root || page).querySelector(sel); }
  function $$(sel, root) { return Array.prototype.slice.call((root || page).querySelectorAll(sel)); }
  function fmt(ts) {
    if (!ts) return '';
    var d = new Date(ts);
    if (isNaN(d.getTime())) return String(ts);
    var p = function (n) { return String(n).padStart(2, '0'); };
    return d.getFullYear() + '-' + p(d.getMonth() + 1) + '-' + p(d.getDate()) + ' ' + p(d.getHours()) + ':' + p(d.getMinutes());
  }
  function prefixSlug(s) { return s; }

  var md = window.markdownit ? window.markdownit({ html: false, linkify: true, typographer: true }) : null;
  function render(src) {
    if (!md) return '<pre>' + esc(src) + '</pre>';
    return md.render(src || '');
  }
  function autoSummary(src) {
    return String(src || '').replace(/```[\s\S]*?```/g, ' ').replace(/!\[[^\]]*\]\([^)]*\)/g, '')
      .replace(/\[([^\]]+)\]\([^)]*\)/g, '$1').replace(/[#>*_`~|-]/g, '').replace(/\s+/g, ' ').trim().slice(0, 120);
  }

  // ===================== 写文章 =====================
  if (kind === 'write') {
    var fTitle = $('[data-f-title]'), fTags = $('[data-f-tags]'), fSummary = $('[data-f-summary]');
    var ta = $('[data-f-content]'), preview = $('[data-preview]'), statusEl = $('[data-editor-status]');
    var panes = $('.md-panes');
    var editingId = page.getAttribute('data-post-id') || '';
    var currentUpdatedAt = page.getAttribute('data-updated-at') || '';
    var dirty = false;

    // ============ 标签选择器：现有标签常驻可选，输入框回车新建 ============
    var selectedTags = (fTags.value || '').split(/[,，]/).map(function (t) { return t.trim(); }).filter(Boolean);
    var allTags = [];
    try {
      allTags = (JSON.parse(page.getAttribute('data-all-tags') || '[]') || [])
        .map(function (t) { return typeof t === 'string' ? t : (t && t.name) || ''; })
        .filter(Boolean);
    } catch (e) { allTags = []; }
    var chipsBox = $('[data-tag-chips]'), tagInput = $('[data-tag-input]'), bankBox = $('[data-tag-bank]');

    function syncTags() { fTags.value = selectedTags.join(', '); }
    function renderChips() {
      chipsBox.innerHTML = selectedTags.map(function (t, i) {
        return '<span class="tag-chip">' + esc(t) +
          '<button type="button" class="tag-chip-x" data-tag-remove="' + i + '" aria-label="删除标签 ' + esc(t) + '">&times;</button></span>';
      }).join('');
      syncTags();
    }
    // 现有标签库：常驻显示在输入框上方，已选中的高亮，点击切换选中/取消
    function renderBank() {
      if (!allTags.length) { bankBox.hidden = true; return; }
      bankBox.hidden = false;
      bankBox.innerHTML = allTags.map(function (t) {
        var on = selectedTags.indexOf(t) !== -1;
        return '<button type="button" class="tag-bank-item' + (on ? ' on' : '') + '" data-tag-name="' + esc(t) +
          '" aria-pressed="' + (on ? 'true' : 'false') + '">' + esc(t) + '</button>';
      }).join('');
    }
    function addTag(name) {
      name = (name || '').trim();
      if (!name) return;
      if (selectedTags.indexOf(name) !== -1) { tagInput.value = ''; return; }
      if (selectedTags.length >= 8) { flash('最多添加 8 个标签', true); return; }
      selectedTags.push(name);
      renderChips(); renderBank(); markDirty(); tagInput.value = ''; tagInput.focus();
    }
    function removeTag(name) {
      var i = selectedTags.indexOf(name);
      if (i === -1) return;
      selectedTags.splice(i, 1);
      renderChips(); renderBank(); markDirty();
    }

    renderChips(); renderBank();
    chipsBox.addEventListener('click', function (e) {
      var btn = e.target.closest('[data-tag-remove]');
      if (!btn) return;
      removeTag(selectedTags[Number(btn.getAttribute('data-tag-remove'))]);
    });
    bankBox.addEventListener('click', function (e) {
      var item = e.target.closest('[data-tag-name]');
      if (!item) return;
      var name = item.getAttribute('data-tag-name');
      if (selectedTags.indexOf(name) !== -1) removeTag(name);
      else addTag(name);
    });
    tagInput.addEventListener('keydown', function (e) {
      if (e.key === 'Enter') {
        e.preventDefault();
        addTag(tagInput.value);
      } else if (e.key === 'Backspace' && !tagInput.value && selectedTags.length) {
        removeTag(selectedTags[selectedTags.length - 1]);
      }
    });
    // ===================== 标签选择器结束 =====================

    var timer;
    function refreshPreview() { preview.innerHTML = render(ta.value) || '<p class="md-placeholder">预览区</p>'; }
    function markDirty() {
      dirty = true;
      statusEl.textContent = '未保存';
      clearTimeout(timer);
      timer = setTimeout(refreshPreview, 120);
    }
    refreshPreview();
    [fTitle, fTags, fSummary, ta].forEach(function (el) { el.addEventListener('input', markDirty); });
    window.addEventListener('beforeunload', function (e) { if (dirty) { e.preventDefault(); e.returnValue = ''; } });

    function flash(msg, isErr) {
      statusEl.textContent = msg;
      statusEl.classList.toggle('error', !!isErr);
    }

    function collect(status) {
      var title = fTitle.value.trim();
      if (!title) { fTitle.focus(); flash('请填写标题', true); return null; }
      if (status === 'published' && !ta.value.trim()) { ta.focus(); flash('正文不能为空', true); return null; }
      var tags = selectedTags.slice(0, 8);
      return {
        title: title,
        summary: fSummary.value.trim() || autoSummary(ta.value),
        tags: tags,
        content: ta.value,
        status: status
      };
    }

    async function persist(status, goManage) {
      var payload = collect(status);
      if (!payload) return;
      var saveBtn = $('[data-save-draft]'), pubBtn = $('[data-publish]');
      saveBtn.disabled = true; pubBtn.disabled = true;
      var result;
      if (editingId) {
        payload.updated_at = currentUpdatedAt;
        result = await window.BlogAPI.updatePost(editingId, payload);
      } else {
        result = await window.BlogAPI.createPost(payload);
      }
      saveBtn.disabled = false; pubBtn.disabled = false;
      if (!result) {
        flash(window.BlogAPI.getLastError() || '保存失败', true);
        return;
      }
      dirty = false;
      editingId = result.id;
      currentUpdatedAt = result.updatedAt;
      page.setAttribute('data-post-id', editingId);
      page.setAttribute('data-updated-at', currentUpdatedAt);
      flash(status === 'published' ? '已发布' : '草稿已保存 ' + fmt(result.updatedAt).slice(11), false);
      if (goManage) location.href = '/manage';
      else if (!new URLSearchParams(location.search).get('id')) {
        history.replaceState(null, '', '/write?id=' + encodeURIComponent(prefixSlug(editingId)));
      }
    }
    $('[data-save-draft]').addEventListener('click', function () { persist('draft', false); });
    $('[data-publish]').addEventListener('click', function () { persist('published', true); });

    // 工具栏
    function wrap(before, after, placeholder) {
      var s = ta.selectionStart, e = ta.selectionEnd, v = ta.value;
      var sel = v.slice(s, e) || placeholder;
      ta.value = v.slice(0, s) + before + sel + after + v.slice(e);
      ta.focus();
      ta.setSelectionRange(s + before.length, s + before.length + sel.length);
      markDirty();
    }
    function linePrefix(prefixFn) {
      var v = ta.value, s = ta.selectionStart, e = ta.selectionEnd;
      var ls = v.lastIndexOf('\n', s - 1) + 1;
      var le = v.indexOf('\n', e); if (le < 0) le = v.length;
      var lines = v.slice(ls, le).split('\n').map(function (l, i) { return prefixFn(i) + l; });
      var out = lines.join('\n');
      ta.value = v.slice(0, ls) + out + v.slice(le);
      ta.focus();
      ta.setSelectionRange(ls, ls + out.length);
      markDirty();
    }
    function insertBlock(text) {
      var s = ta.selectionStart, v = ta.value;
      var pre = s > 0 && v[s - 1] !== '\n' ? '\n\n' : '';
      ta.value = v.slice(0, s) + pre + text + '\n' + v.slice(ta.selectionEnd);
      var pos = s + pre.length + text.length + 1;
      ta.focus(); ta.setSelectionRange(pos, pos);
      markDirty();
    }
    var actions = {
      h2: function () { linePrefix(function () { return '## '; }); },
      bold: function () { wrap('**', '**', '加粗文字'); },
      italic: function () { wrap('*', '*', '斜体文字'); },
      strike: function () { wrap('~~', '~~', '删除线'); },
      quote: function () { linePrefix(function () { return '> '; }); },
      ul: function () { linePrefix(function () { return '- '; }); },
      ol: function () { linePrefix(function (i) { return (i + 1) + '. '; }); },
      code: function () { wrap('`', '`', 'code'); },
      codeblock: function () { wrap('\n```js\n', '\n```\n', '// 代码'); },
      link: function () { wrap('[', '](https://)', '链接文字'); },
      image: function () { wrap('![', '](https://)', '图片描述'); },
      hr: function () { insertBlock('---'); },
      table: function () { insertBlock('| 列 1 | 列 2 |\n| --- | --- |\n| 内容 | 内容 |'); }
    };
    $$('[data-md]').forEach(function (b) {
      b.addEventListener('mousedown', function (e) { e.preventDefault(); });
      b.addEventListener('click', function () { actions[b.getAttribute('data-md')](); });
    });
    $$('[data-view]').forEach(function (b) {
      b.addEventListener('click', function () {
        panes.setAttribute('data-panes', b.getAttribute('data-view'));
        $$('[data-view]').forEach(function (x) { x.classList.toggle('active', x === b); });
      });
    });
    ta.addEventListener('keydown', function (e) {
      var mod = e.ctrlKey || e.metaKey;
      if (e.key === 'Tab') {
        e.preventDefault();
        var s = ta.selectionStart;
        ta.value = ta.value.slice(0, s) + '  ' + ta.value.slice(ta.selectionEnd);
        ta.setSelectionRange(s + 2, s + 2);
        markDirty();
      } else if (mod && e.key.toLowerCase() === 'b') { e.preventDefault(); actions.bold(); }
      else if (mod && e.key.toLowerCase() === 'i') { e.preventDefault(); actions.italic(); }
      else if (mod && e.key.toLowerCase() === 'k') { e.preventDefault(); actions.link(); }
    });
    document.addEventListener('keydown', function (e) {
      if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === 's') { e.preventDefault(); persist('draft', false); }
    });
    ta.addEventListener('scroll', function () {
      var r = ta.scrollTop / Math.max(1, ta.scrollHeight - ta.clientHeight);
      preview.scrollTop = r * (preview.scrollHeight - preview.clientHeight);
    });
  }

  // ===================== 文章管理 =====================
  if (kind === 'manage') {
    var listEl = $('[data-manage-list]'), emptyEl = $('[data-manage-empty]');
    var filter = $('[data-filter].active') ? $('[data-filter].active').getAttribute('data-filter') : 'all';
    var searchEl = $('[data-manage-search]');
    var query = searchEl ? searchEl.value.trim() : '';

    // 首屏数据来自 SSR 渲染的 .manage-item，避免额外请求
    var all = $$('.manage-item').map(function (row) {
      return {
        id: row.getAttribute('data-id'),
        title: row.getAttribute('data-title') || '',
        status: row.getAttribute('data-status') || 'draft',
        tags: (row.getAttribute('data-tags') || '').split(/\s+/).filter(Boolean),
        summary: row.getAttribute('data-summary') || '',
        updatedAt: row.getAttribute('data-updated') || ''
      };
    });

    function manageRow(p) {
      var pub = p.status === 'published';
      return '<div class="manage-item" data-id="' + esc(p.id) + '" data-status="' + esc(p.status) + '" data-title="' + esc(p.title) + '" data-tags="' + esc((p.tags || []).join(' ')) + '" data-summary="' + esc(p.summary || '') + '">' +
        '<div class="manage-main">' +
          '<a class="manage-title" href="/preview/' + encodeURIComponent(p.id) + '">' + esc(p.title) + '</a>' +
          '<div class="manage-meta"><span class="badge ' + (pub ? 'pub' : 'draft') + '">' + (pub ? '已发布' : '草稿') + '</span>' +
            '<span>更新于 ' + fmt(p.updatedAt) + '</span>' +
            (p.tags || []).map(function (t) { return '<span class="manage-tag">' + esc(t) + '</span>'; }).join('') +
          '</div>' +
          (p.summary ? '<p class="manage-summary">' + esc(p.summary) + '</p>' : '') +
        '</div>' +
        '<div class="manage-ops">' +
          '<a class="op" href="/preview/' + encodeURIComponent(p.id) + '">查看</a>' +
          '<a class="op" href="/write?id=' + encodeURIComponent(p.id) + '">编辑</a>' +
          '<button type="button" class="op" data-toggle>' + (pub ? '撤回为草稿' : '发布') + '</button>' +
          '<button type="button" class="op danger" data-del>删除</button>' +
        '</div></div>';
    }

    function draw(rows) {
      var q = query.toLowerCase();
      var visible = (rows || all).filter(function (p) {
        if (filter !== 'all' && p.status !== filter) return false;
        return !q || (p.title + ' ' + (p.tags || []).join(' ')).toLowerCase().indexOf(q) !== -1;
      });
      listEl.innerHTML = visible.length ? visible.map(manageRow).join('')
        : '<p class="manage-empty">没有符合条件的文章</p>';
      emptyEl.hidden = all.length > 0;
    }

    async function reloadFromServer() {
      var data = await window.BlogAPI.myPosts({ status: 'all', pageSize: 200 });
      if (!data) return;
      all = data.list;
      ['all', 'published', 'draft'].forEach(function (k) {
        var el = $('[data-count="' + k + '"]');
        if (el) el.textContent = data.counts[k];
      });
      draw(all);
    }

    $$('[data-filter]').forEach(function (btn) {
      btn.addEventListener('click', function (e) {
        e.preventDefault();
        filter = btn.getAttribute('data-filter');
        $$('[data-filter]').forEach(function (x) { x.classList.toggle('active', x === btn); });
        draw();
      });
    });
    if (searchEl) searchEl.addEventListener('input', function (e) { query = e.target.value.trim(); draw(); });

    listEl.addEventListener('click', async function (e) {
      var item = e.target.closest('.manage-item');
      if (!item) return;
      var id = item.getAttribute('data-id');
      var post = all.filter(function (p) { return p.id === id; })[0];
      if (!post) return;
      if (e.target.closest('[data-del]')) {
        if (!confirm('确定删除《' + post.title + '》吗？此操作不可恢复。')) return;
        var gone = await window.BlogAPI.deletePost(id);
        if (!gone) return alert(window.BlogAPI.getLastError() || '删除失败');
        await reloadFromServer();
      } else if (e.target.closest('[data-toggle]')) {
        var next = post.status === 'published' ? 'draft' : 'published';
        var changed = await window.BlogAPI.setPostStatus(id, next);
        if (!changed) return alert(window.BlogAPI.getLastError() || '操作失败');
        await reloadFromServer();
      }
    });
  }
})();
