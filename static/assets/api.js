/**
 * BlogMe SSR 版 API 客户端（原生 fetch，零依赖）。
 * 与页面同源：HTML / static / api/v1 全部由 Rust SSR 服务提供。
 * 响应体约定：{ code: 0, message: '', data: ... }
 * 所有写请求自动带 X-Timestamp / X-Nonce / X-CSRF-Token。
 */
(function (global) {
  'use strict';

  var DEFAULT_BASE = '/api/v1';
  var override = global.BLOG_API_CONFIG || {};
  var API_BASE = String(override.apiBase || DEFAULT_BASE).replace(/\/+$/, '');
  var lastError = '';

  function csrfToken() {
    var meta = document.querySelector('meta[name="csrf-token"]');
    return meta ? meta.getAttribute('content') || '' : '';
  }

  function setCsrfToken(token) {
    var meta = document.querySelector('meta[name="csrf-token"]');
    if (meta && token) meta.setAttribute('content', token);
  }

  function generateNonce() {
    var bytes = new Uint8Array(12);
    if (global.crypto && global.crypto.getRandomValues) global.crypto.getRandomValues(bytes);
    else for (var i = 0; i < bytes.length; i++) bytes[i] = Math.floor(Math.random() * 256);
    return Array.prototype.map.call(bytes, function (b) { return ('0' + b.toString(16)).slice(-2); }).join('');
  }

  function normalizeComment(c) {
    if (!c) return c;
    return Object.assign({}, c, {
      authorName: c.authorName || c.nickname || '访客',
      replies: (c.replies || []).map(normalizeComment)
    });
  }

  async function request(endpoint, options) {
    options = options || {};
    var method = String(options.method || 'GET').toUpperCase();
    var url = API_BASE + (endpoint.charAt(0) === '/' ? '' : '/') + endpoint;

    if (options.query) {
      var params = new URLSearchParams();
      Object.keys(options.query).forEach(function (k) {
        var v = options.query[k];
        if (v !== undefined && v !== null && v !== '') params.append(k, v);
      });
      var qs = params.toString();
      if (qs) url += (url.indexOf('?') === -1 ? '?' : '&') + qs;
    }

    var headers = new Headers(options.headers || {});
    if (['POST', 'PUT', 'PATCH', 'DELETE'].indexOf(method) !== -1) {
      headers.set('X-Timestamp', String(Math.floor(Date.now() / 1000)));
      headers.set('X-Nonce', generateNonce());
      headers.set('X-CSRF-Token', csrfToken());
    }

    lastError = '';
    try {
      var response = await fetch(url, {
        method: method,
        headers: headers,
        body: options.body,
        credentials: 'same-origin',
        cache: options.cache
      });
      var rotated = response.headers.get('X-CSRF-Token');
      if (rotated) setCsrfToken(rotated);
      var payload = null;
      try { payload = await response.json(); } catch (_) { /* 非 JSON */ }
      if (!response.ok || !payload || payload.code !== 0) {
        throw new Error((payload && payload.message) || ('HTTP ' + response.status));
      }
      return payload.data;
    } catch (err) {
      lastError = (err && err.message) || '请求失败';
      console.error('[BlogAPI] ' + method + ' ' + endpoint + ' 失败:', err);
      return null;
    }
  }

  function get(endpoint, query, options) {
    return request(endpoint, Object.assign({}, options || {}, { method: 'GET', query: query }));
  }
  function postJSON(endpoint, body, options) {
    return request(endpoint, Object.assign({}, options || {}, {
      method: 'POST',
      headers: Object.assign({ 'Content-Type': 'application/json' }, (options && options.headers) || {}),
      body: JSON.stringify(body || {})
    }));
  }
  function send(method, endpoint, body) {
    return request(endpoint, {
      method: method,
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify(body || {})
    });
  }

  var api = {
    config: { apiBase: API_BASE },
    request: request,
    get: get,
    post: postJSON,
    getLastError: function () { return lastError; },
    generateNonce: generateNonce,
    csrfToken: csrfToken,

    // 公开内容
    getPosts: function (params) { return get('/posts', params); },
    postsPage: function (cursor, q, limit) {
      return get('/posts/page', { cursor: cursor || '', q: q || '', limit: limit || 5 });
    },
    getPost: function (slug) { return get('/posts/' + encodeURIComponent(slug)); },
    getComments: async function (slug) {
      var data = await get('/posts/' + encodeURIComponent(slug) + '/comments');
      if (!data) return null;
      var list = (data.list || []).map(normalizeComment);
      list.apiTotal = data.total;
      return { list: list, total: data.total };
    },
    getTags: function () { return get('/tags'); },
    getArchives: function () { return get('/archives'); },
    getLinks: function () { return get('/friend-links'); },
    getSiteConfig: function () { return get('/site/config'); },

    // 互动
    recordView: function (slug) { return postJSON('/posts/' + encodeURIComponent(slug) + '/view'); },
    postComment: function (slug, payload) {
      return postJSON('/posts/' + encodeURIComponent(slug) + '/comments', payload);
    },
    likeComment: function (id) { return postJSON('/comments/' + encodeURIComponent(id) + '/like'); },
    submitMessage: function (payload) { return postJSON('/messages', payload); },

    // 认证
    register: function (payload) { return postJSON('/auth/register', payload); },
    login: function (payload) { return postJSON('/auth/login', payload); },
    logout: function () { return postJSON('/auth/logout', {}); },
    me: function () { return get('/auth/me'); },
    getProfile: function () { return get('/me/profile'); },
    saveProfile: function (payload) { return send('PUT', '/me/profile', payload); },

    // 我的文章
    myPosts: function (params) { return get('/me/posts', params); },
    myPost: function (id) { return get('/me/posts/' + encodeURIComponent(id)); },
    createPost: function (payload) { return postJSON('/me/posts', payload); },
    updatePost: function (id, payload) { return send('PUT', '/me/posts/' + encodeURIComponent(id), payload); },
    setPostStatus: function (id, status) {
      return send('PATCH', '/me/posts/' + encodeURIComponent(id) + '/status', { status: status });
    },
    deletePost: function (id) { return send('DELETE', '/me/posts/' + encodeURIComponent(id), {}); },
    previewMarkdown: function (content) { return postJSON('/markdown/preview', { content: content }); }
  };

  global.BlogAPI = api;
})(window);
