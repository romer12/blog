/// 首次启动的初始数据，编译期内嵌，不再依赖外部 seed.json 文件。
pub const SEED_JSON: &str = r###"{
  "posts": [
    {
      "slug": "hello-blog-me",
      "title": "BlogMe 上线记：从零搭建一个结构化技术博客",
      "summary": "一次把「写作体验」和「阅读结构」放在第一位的前端实践记录。",
      "author": "BlogMe Author",
      "publishedAt": "2026-11-20",
      "views": 128,
      "category": "前端",
      "tags": [
        "前端",
        "随笔"
      ],
      "colors": [
        "#6366F1",
        "#8B5CF6"
      ],
      "content": "## 为什么再做一次博客\n\n市面上成熟的博客系统很多，但想要一套**完全可控**、结构清晰、写作与阅读都舒服的界面，还是自己动手更直接。BlogMe 的目标很简单：内容优先，交互克制。\n\n## 设计原则\n\n### 1. 结构先于装饰\n\n页面被拆成内容区、侧边栏和吸顶组件三个部分。目录在正文、侧栏、移动端浮层三处保持一致，读者随时知道自己在哪里。\n\n### 2. 依赖越少越好\n\n图标使用本地内联 SVG，正文使用内置渲染器。即使没有外网、没有后端，页面也能完整呈现。\n\n> 一个博客最糟糕的体验，不是样式朴素，而是打开之后什么都没有。\n\n### 3. 写作用 Markdown\n\n写作时只需要关心内容本身，标题层级会自动生成目录。\n\n## 下一步\n\n- 完善标签与分类的联动\n- 增加代码高亮和阅读进度\n- 后端就绪后切换回 API 数据源"
    },
    {
      "slug": "vue3-composition-api",
      "title": "Vue 3 组合式 API 实践笔记",
      "summary": "从选项式迁移到组合式 API 时，真正提升可维护性的几个习惯。",
      "author": "BlogMe Author",
      "publishedAt": "2026-11-15",
      "views": 96,
      "category": "前端",
      "tags": [
        "前端",
        "Vue"
      ],
      "colors": [
        "#0EA5E9",
        "#22C55E"
      ],
      "content": "## 为什么要换\n\n组合式 API 解决的核心问题是**关注点分散**：同一个功能的代码不再被拆到 data、methods、watch 等不同区块里。\n\n## 我习惯的组织方式\n\n### 按功能拆分 composable\n\n把请求、状态、副作用封进独立文件，组件只做编排。\n\n```js\nimport { ref, onMounted } from \"vue\";\n\nexport function useArticles() {\n  const list = ref([]);\n  const loading = ref(false);\n  onMounted(async () => { list.value = await fetchList(); });\n  return { list, loading };\n}\n```\n\n### 明确响应式边界\n\n不需要响应式的数据就别用 ref，避免过度代理带来的心智负担。\n\n## 小结\n\n工具本身不保证质量，清晰的边界和命名才会。"
    },
    {
      "slug": "css-grid-layout",
      "title": "CSS Grid 布局速查：两栏博客是这样排出来的",
      "summary": "用最小的最少代码实现自适应的内容区与侧栏布局。",
      "author": "BlogMe Author",
      "publishedAt": "2026-11-08",
      "views": 74,
      "category": "CSS",
      "tags": [
        "前端",
        "CSS"
      ],
      "colors": [
        "#F59E0B",
        "#EF4444"
      ],
      "content": "## 基本骨架\n\n主体区域使用 Grid 分成两栏，窄屏下自动折叠成单栏。\n\n```css\n.site-main {\n  display: grid;\n  grid-template-columns: 1fr 300px;\n  gap: 2rem;\n}\n```\n\n## 关键细节\n\n### min-width: 0\n\n网格项默认 min-width 为 auto，长内容会把布局撑破，记得重置。\n\n### 响应式断点\n\n在 1024px 以下隐藏侧栏，文章正文占满宽度，移动端阅读更舒适。\n\n## 结语\n\nGrid 的价值在于把「布局意图」直接写进 CSS，而不是靠一堆嵌套容器。"
    },
    {
      "slug": "javascript-event-loop",
      "title": "再谈 JavaScript 事件循环：宏任务与微任务",
      "summary": "通过几个具体例子，理清异步代码真正的执行顺序。",
      "author": "BlogMe Author",
      "publishedAt": "2026-10-28",
      "views": 152,
      "category": "JavaScript",
      "tags": [
        "JavaScript",
        "基础"
      ],
      "colors": [
        "#FACC15",
        "#F97316"
      ],
      "content": "## 一句话概括\n\n同步代码执行完 → 清空微任务队列 → 取一个宏任务执行 → 再清空微任务，如此循环。\n\n## 示例\n\n```js\nconsole.log(\"start\");\nsetTimeout(() => console.log(\"timeout\"), 0);\nPromise.resolve().then(() => console.log(\"promise\"));\nconsole.log(\"end\");\n// start → end → promise → timeout\n```\n\n## 常见误区\n\n- `setTimeout(fn, 0)` 并不是立即执行\n- Promise 回调属于微任务，优先级高于定时器\n- 大量微任务会阻塞渲染，注意拆分\n\n## 实践建议\n\n遇到顺序问题先画队列，不要凭直觉猜。"
    },
    {
      "slug": "markdown-writing-tips",
      "title": "用 Markdown 写技术文章的正确姿势",
      "summary": "标题层级、代码块和列表，这些细节决定了文章的可用性。",
      "author": "BlogMe Author",
      "publishedAt": "2026-10-16",
      "views": 63,
      "category": "随笔",
      "tags": [
        "随笔",
        "Markdown"
      ],
      "colors": [
        "#14B8A6",
        "#3B82F6"
      ],
      "content": "## 标题是结构，不是字号\n\n标题层级应当反映内容的从属关系，读者依赖它生成目录、快速定位。\n\n## 代码要能复制\n\n使用带语言标记的代码块，并给出完整可运行的片段。\n\n## 列表要有信息量\n\n- 每条只说一件事\n- 保持句式一致\n- 不要把整段文字塞进列表\n\n## 最后一步\n\n写完通读一遍，删掉所有「众所周知」。"
    },
    {
      "slug": "modern-frontend-engineering",
      "title": "从零构建现代前端工程体系：一份完整实践指南",
      "summary": "覆盖工程初始化、构建工具、类型系统、样式体系、组件设计、质量保障、性能优化到部署监控的完整实践记录，附大量可直接复用的配置示例与踩坑经验。",
      "author": "BlogMe Author",
      "publishedAt": "2026-11-25",
      "views": 233,
      "category": "前端",
      "tags": [
        "前端",
        "工程化",
        "最佳实践"
      ],
      "colors": [
        "#4F46E5",
        "#06B6D4"
      ],
      "content": "## 写在前面\n\n工程化不是把工具堆得越多越好，而是让团队协作更顺、让问题更早暴露、让交付更可预测。这篇文章把我近两年搭建和维护前端工程的经验完整梳理一遍，从最基础的目录结构一直写到线上监控。\n\n> 如果你只想解决眼前的一个具体问题，可以直接跳到对应章节；如果你正准备从零开始一个项目，建议按顺序读完。\n\n### 这篇文章覆盖什么\n\n- 工程初始化与目录约定\n- 构建工具与环境变量\n- TypeScript 落地策略\n- 样式体系与暗色模式\n- 组件分层与设计系统\n- 测试、CI 与质量保障\n- 性能优化与线上监控\n\n## 一、工程初始化\n\n万事开头难，一个项目最初的二十分钟往往决定了后面两年的维护成本。\n\n### 1.1 包管理器选择\n\nnpm、pnpm、yarn 都能用，关键是把团队的选择锁死在 `packageManager` 字段里，避免每个人装出来的依赖树都不一样。\n\n```json\n{\n  \"packageManager\": \"pnpm@9.12.0\",\n  \"engines\": { \"node\": \">=20.0.0\" }\n}\n```\n\n### 1.2 目录结构约定\n\n目录结构不需要花哨，按职责划分即可：\n\n```text\nsrc/\n├── assets/      # 静态资源\n├── components/  # 通用组件\n├── composables/ # 组合式逻辑\n├── layouts/     # 页面骨架\n├── pages/       # 路由页面\n├── stores/      # 状态管理\n├── styles/      # 全局样式与设计令牌\n└── utils/       # 纯函数工具\n```\n\n### 1.3 代码规范工具链\n\nESLint 负责代码质量，Prettier 负责格式，Stylelint 负责样式。三者一定要通过配置避免互相打架：让 Prettier 管格式，ESLint 只管逻辑规则。\n\n```bash\npnpm add -D eslint prettier eslint-config-prettier\npnpm add -D @typescript-eslint/parser @typescript-eslint/eslint-plugin\n```\n\n### 1.4 Git 提交规范\n\n用 Husky + lint-staged 在提交前做一次快速检查，比在 CI 上失败再回来改要省时间得多。\n\n## 二、构建工具配置\n\n构建工具的核心职责是把源码变成可交付的产物，同时提供顺滑的开发体验。\n\n### 2.1 Vite 基础配置\n\nVite 的默认配置已经足够好，真正需要改的通常只有别名和代理。\n\n```ts\nimport { defineConfig } from 'vite'\nimport vue from '@vitejs/plugin-vue'\n\nexport default defineConfig({\n  plugins: [vue()],\n  resolve: {\n    alias: { '@': new URL('./src', import.meta.url).pathname }\n  },\n  server: {\n    proxy: { '/api': 'http://localhost:8081' }\n  }\n})\n```\n\n### 2.2 环境变量与多环境\n\n环境变量必须以 `VITE_` 前缀开头才会暴露给客户端。不要在这里放任何密钥。\n\n```text\n.env                # 所有环境\n.env.development     # 开发环境\n.env.production      # 生产环境\n.env.local           # 本地覆盖，不提交\n```\n\n### 2.3 构建产物分析\n\n打包完先看体积再优化。`rollup-plugin-visualizer` 能生成一张依赖体积图，通常能一眼看到几个不该进主包的大块头。\n\n```bash\npnpm add -D rollup-plugin-visualizer\npnpm build && open stats.html\n```\n\n### 2.4 缓存与增量构建\n\nCI 里把 `node_modules/.vite` 和 pnpm store 缓存起来，二次构建能从三分钟压到四十秒左右。\n\n## 三、TypeScript 落地\n\n类型系统不是负担，而是把运行时错误提前到编辑期的最好方式。\n\n### 3.1 tsconfig 关键项\n\n`strict` 必须开。很多团队为了赶进度关掉它，最后付出的是十倍的调试时间。\n\n```json\n{\n  \"compilerOptions\": {\n    \"strict\": true,\n    \"noUnusedLocals\": true,\n    \"noUncheckedIndexedAccess\": true,\n    \"paths\": { \"@/*\": [\"./src/*\"] }\n  }\n}\n```\n\n### 3.2 类型声明管理\n\n全局类型放在 `src/types` 下，用 `declare module` 扩展第三方库时一定要写清注释，说明扩展的目的。\n\n### 3.3 渐进迁移策略\n\n老项目不要一次性全改。先把 `allowJs` 打开，逐个文件加 `// @ts-check`，再慢慢把文件改成 `.ts`。\n\n### 3.4 常见类型陷阱\n\n- `any` 会传染，一旦出现就沿着调用链扩散\n- 断言 `as` 是逃生舱，用之前先问自己是不是类型设计有问题\n- 联合类型收窄要靠类型守卫，不要靠直觉\n\n## 四、样式体系\n\n样式方案的选择要服从团队规模：小团队用原生 CSS 变量就够，大团队才需要设计令牌工具链。\n\n### 4.1 设计令牌\n\n把颜色、间距、圆角、阴影统一成 CSS 变量，改主题时只改一处。\n\n```css\n:root {\n  --bg: #f7f8fa;\n  --surface: #fff;\n  --text: #1f2329;\n  --accent: #4f46e5;\n  --radius: 12px;\n}\n```\n\n### 4.2 组件样式组织\n\n每个组件的样式跟着组件走，公共样式才放全局。这样删组件的时候能连样式一起删干净。\n\n### 4.3 暗色模式\n\n用 `data-theme` 属性切换，把主题偏好写进 localStorage，并尊重系统的 `prefers-color-scheme`。\n\n```js\nconst saved = localStorage.getItem('theme')\nconst dark = saved === 'dark'\ndocument.documentElement.dataset.theme = dark ? 'dark' : 'light'\n```\n\n### 4.4 响应式断点\n\n断点不要按设备名命名，按布局本身命名：`md`、`lg` 比 `tablet`、`desktop` 更耐用。\n\n## 五、组件与设计系统\n\n组件库的价值在于约束，而不是封装。\n\n### 5.1 组件分层\n\n基础组件（Button、Input）、业务组件（UserCard）、页面组件三层就够，再多层就没必要了。\n\n### 5.2 Props 设计原则\n\nProps 要表达意图而不是实现细节。`variant=\"danger\"` 比 `red={true}` 好，因为前者允许你以后改配色而不改调用方。\n\n### 5.3 文档驱动开发\n\n用 Storybook 或 VitePress 给组件写示例，写不出来的组件通常说明抽象有问题。\n\n### 5.4 可访问性检查清单\n\n- 所有交互元素可键盘到达\n- 图片必须有 alt\n- 颜色不是唯一的信息载体\n- 表单错误要关联到具体字段\n\n## 六、质量保障\n\n测试不是为了证明代码正确，而是为了让修改变得安全。\n\n### 6.1 单元测试\n\nVitest 上手快，和 Vite 共用配置。优先测纯函数和 composable，不要测实现细节。\n\n```ts\nimport { describe, it, expect } from 'vitest'\nimport { formatDate } from '@/utils/date'\n\ndescribe('formatDate', () => {\n  it('formats ISO date', () => {\n    expect(formatDate('2026-11-25')).toBe('2026年11月25日')\n  })\n})\n```\n\n### 6.2 E2E 测试\n\nPlaywright 覆盖关键路径即可：登录、发帖、评论。不要试图覆盖所有分支，维护成本会失控。\n\n### 6.3 CI 流水线\n\n流水线按「快反馈在前，慢检查在后」排序：类型检查 → lint → 单元测试 → 构建 → E2E。\n\n### 6.4 失败处理\n\nCI 失败一定要有人看。把通知发到团队频道，而不是发到没人订阅的邮箱。\n\n## 七、性能优化\n\n优化之前先测量，否则你只是在猜。\n\n### 7.1 代码分割\n\n路由级的动态 import 是性价比最高的优化，能让首屏包体积立刻下降。\n\n```ts\nconst routes = [\n  { path: '/about', component: () => import('@/pages/About.vue') }\n]\n```\n\n### 7.2 资源预加载\n\n关键字体用 `preload`，首屏图片用 `fetchpriority=\"high\"`，第三方脚本一律 `async`。\n\n### 7.3 运行时指标\n\n关注 LCP、INP、CLS 三个核心指标，它们分别对应加载、交互、视觉稳定性。\n\n### 7.4 常见反模式\n\n- 在循环里创建对象\n- 用 CSS 动画触发 layout\n- 一次性渲染上万条列表\n- 把大 JSON 放在主线程解析\n\n## 八、部署与监控\n\n上线不是终点，而是观测的起点。\n\n### 8.1 静态托管\n\n纯静态站点可以直接丢到 CDN，配合 HTTP 缓存头能拿到极快的首屏。\n\n### 8.2 错误上报\n\n接入 Sentry 之类的工具，捕获未处理异常和 Promise rejection，并带上版本号。\n\n### 8.3 性能监控\n\n用 Web Vitals 采集真实用户数据，比实验室数据更能反映体验。\n\n### 8.4 回滚预案\n\n每次发布都要能一键回滚。发布前先确认回滚路径可用，否则不要发。\n\n## 写在最后\n\n工程体系没有终点，只有不断演进。希望这份清单能帮你少踩几个我踩过的坑。\n"
    },
    {
      "slug": "browser-rendering-deep-dive",
      "title": "浏览器渲染原理深度解析：从 URL 到像素的完整旅程",
      "summary": "一篇把导航、解析、布局、绘制、合成讲透的长文，包含 30 余个层级标题，专门用来检验多级目录的渲染与滚动同步效果。",
      "author": "BlogMe Author",
      "publishedAt": "2026-11-25",
      "views": 301,
      "category": "前端",
      "tags": [
        "前端",
        "浏览器",
        "性能优化"
      ],
      "colors": [
        "#0891B2",
        "#4F46E5"
      ],
      "content": "## 第一章：从输入 URL 开始\n\n当你在地址栏敲下回车，浏览器要做的事情远比想象中多。这一章先把整个流程串起来，后面再逐段拆开。\n\n### 1.1 导航流程总览\n\n#### 1.1.1 URL 解析\n\n浏览器先判断输入是搜索词还是 URL，然后补齐协议、解析出 host、path、port 等信息。\n\n#### 1.1.2 DNS 查询\n\n依次查浏览器缓存、系统缓存、hosts 文件、递归 DNS 服务器，拿到 IP 地址。\n\n#### 1.1.3 TCP 与 TLS\n\n三次握手建立连接，HTTPS 还要完成 TLS 握手交换密钥。\n\n```text\nDNS -> TCP 三次握手 -> TLS 握手 -> HTTP 请求 -> 响应\n```\n\n### 1.2 响应处理\n\n#### 1.2.1 状态码与缓存\n\n200、304、301、404 这些状态码决定了后续是解析内容还是走缓存。\n\n#### 1.2.2 内容编码\n\ngzip / br 压缩在传输层解压，这一步通常透明但会影响首字节时间。\n\n## 第二章：HTML 解析与 DOM 构建\n\n### 2.1 字节到字符\n\n#### 2.1.1 解码\n\n根据 Content-Type 或 meta charset 把字节流解码成字符串。\n\n#### 2.1.2 分词\n\n分词器把字符串切成 token，比如 `<div>`、`</div>`、属性、文本节点。\n\n### 2.2 树构建\n\n#### 2.2.1 DOM 树\n\ntoken 依次入栈形成 DOM 树，遇到 script 可能阻塞解析。\n\n#### 2.2.2 CSSOM 树\n\nCSS 同样被解析成树状结构，样式计算时会做层叠与继承。\n\n### 2.3 阻塞与优化\n\n#### 2.3.1 关键渲染路径\n\nDOM 和 CSSOM 都构建完才能进入渲染树，任何一环慢都会拖慢首屏。\n\n#### 2.3.2 defer 与 async\n\n```html\n<script src=\"a.js\" defer></script>\n<script src=\"b.js\" async></script>\n```\n\n## 第三章：渲染树与布局\n\n### 3.1 渲染树构建\n\n#### 3.1.1 可见性过滤\n\ndisplay:none 的节点不进渲染树，visibility:hidden 的会进但不绘制。\n\n#### 3.1.2 伪元素\n\n::before / ::after 会作为节点参与渲染树构建。\n\n### 3.2 布局计算\n\n#### 3.2.1 盒模型\n\ncontent、padding、border、margin 共同决定元素占据的空间。\n\n#### 3.2.2 布局模式\n\n普通流、浮动、Flex、Grid 各自的布局算法不同，代价也不同。\n\n### 3.3 重排与重绘\n\n#### 3.3.1 触发重排的操作\n\n- 读写 offsetWidth / scrollTop\n- 改变窗口尺寸\n- 增删 DOM 节点\n\n#### 3.3.2 如何减少\n\n批量读写、使用 transform 代替 top、用 DocumentFragment。\n\n## 第四章：绘制与合成\n\n### 4.1 绘制阶段\n\n#### 4.1.1 绘制顺序\n\n背景、边框、文字、阴影按顺序绘制，层叠上下文决定前后关系。\n\n#### 4.1.2 图层提升\n\n会创建独立图层的属性：transform、opacity、will-change、position:fixed。\n\n### 4.2 合成阶段\n\n#### 4.2.1 合成线程\n\n合成线程在不阻塞主线程的情况下把图层合成最终图像。\n\n#### 4.2.2 GPU 加速\n\ntransform 和 opacity 动画可以完全在合成线程完成，不触发重排重绘。\n\n```css\n.box {\n  transition: transform .3s;\n  will-change: transform;\n}\n```\n\n## 第五章：性能指标\n\n### 5.1 Core Web Vitals\n\n#### 5.1.1 LCP\n\n最大内容绘制，衡量加载速度，良好阈值 2.5 秒以内。\n\n#### 5.1.2 INP\n\n交互到下一次绘制，衡量响应性，良好阈值 200 毫秒以内。\n\n#### 5.1.3 CLS\n\n累积布局偏移，衡量视觉稳定性，良好阈值 0.1 以内。\n\n### 5.2 采集方式\n\n#### 5.2.1 PerformanceObserver\n\n```js\nconst po = new PerformanceObserver((list) => {\n  for (const entry of list.getEntries()) console.log(entry);\n});\npo.observe({ type: 'largest-contentful-paint' });\n```\n\n#### 5.2.2 实验室与现场数据\n\nLighthouse 是实验室数据，Web Vitals 上报才是真实用户体验。\n\n## 第六章：实战优化清单\n\n### 6.1 加载阶段\n\n#### 6.1.1 压缩与 CDN\n\n静态资源上 CDN，开启 Brotli 压缩和长缓存。\n\n#### 6.1.2 图片优化\n\nWebP/AVIF 格式、响应式 srcset、懒加载。\n\n### 6.2 渲染阶段\n\n#### 6.2.1 Critical CSS\n\n首屏关键样式内联，其余异步加载。\n\n#### 6.2.2 虚拟列表\n\n长列表只渲染可视区域，避免一次性创建上万个节点。\n\n### 6.3 交互阶段\n\n#### 6.3.1 防抖与节流\n\n高频事件用防抖或节流控制执行频率。\n\n#### 6.3.2 时间切片\n\n把长任务拆成多个小任务，用 requestIdleCallback 或 scheduler。\n\n## 结语\n\n理解渲染原理不是为了背流程，而是当性能出问题时知道该往哪里看。"
    }
  ],
  "tags": [
    {
      "name": "前端",
      "slug": "frontend"
    },
    {
      "name": "Vue",
      "slug": "vue"
    },
    {
      "name": "CSS",
      "slug": "css"
    },
    {
      "name": "JavaScript",
      "slug": "javascript"
    },
    {
      "name": "基础",
      "slug": "basic"
    },
    {
      "name": "随笔",
      "slug": "essay"
    },
    {
      "name": "Markdown",
      "slug": "markdown"
    },
    {
      "name": "工程化",
      "slug": "engineering"
    },
    {
      "name": "最佳实践",
      "slug": "best-practice"
    },
    {
      "name": "浏览器",
      "slug": "browser"
    },
    {
      "name": "性能优化",
      "slug": "performance"
    }
  ],
  "links": [
    {
      "name": "Vue.js",
      "url": "https://vuejs.org",
      "description": "渐进式 JavaScript 框架",
      "colors": [
        "#42B883",
        "#35495E"
      ]
    },
    {
      "name": "MDN",
      "url": "https://developer.mozilla.org",
      "description": "Web 技术文档",
      "colors": [
        "#000000",
        "#4B5563"
      ]
    },
    {
      "name": "CSS Tricks",
      "url": "https://css-tricks.com",
      "description": "CSS 技巧与案例",
      "colors": [
        "#E534A6",
        "#7C3AED"
      ]
    }
  ],
  "comments": {
    "hello-blog-me": [
      {
        "authorName": "洛阳",
        "content": "这篇文章写得非常详细，对我学习 JWT 帮助很大！",
        "createdAt": "2026-11-25T11:10:00",
        "likes": 15,
        "replies": [
          {
            "authorName": "张三",
            "content": "同意！特别是中间件那部分讲得很清楚",
            "createdAt": "2026-11-25T12:10:00",
            "likes": 5,
            "replies": [
              {
                "authorName": "王兴阳",
                "content": "是的，这个作者讲得特别细，看了之后很多知识点都通透了",
                "createdAt": "2026-11-25T12:20:00",
                "likes": 5,
                "replies": []
              }
            ]
          }
        ]
      },
      {
        "authorName": "小陈",
        "content": "结构清晰，读起来很舒服！",
        "createdAt": "2026-11-24T18:00:00",
        "likes": 8,
        "replies": []
      },
      {
        "authorName": "阿杰",
        "content": "期待代码高亮功能上线。",
        "createdAt": "2026-11-23T09:30:00",
        "likes": 3,
        "replies": []
      }
    ],
    "vue3-composition-api": [
      {
        "authorName": "阿杰",
        "content": "composable 这块讲得很实用。",
        "createdAt": "2026-11-16T10:00:00",
        "likes": 6,
        "replies": []
      }
    ]
  },
  "messages": [
    {
      "authorName": "小陈",
      "content": "第一篇很赞，收藏了！",
      "createdAt": "2026-11-21"
    },
    {
      "authorName": "Lily",
      "content": "路过留个脚印 👋",
      "createdAt": "2026-11-23"
    }
  ],
  "aboutMe": "## 关于我\n\n你好，我是 **BlogMe Author**，一名喜欢把复杂问题讲简单的前端开发者。\n\n这里记录我在技术学习中的思考、踩过的坑，以及一些工具使用心得。\n\n## 联系方式\n\n- 邮箱：hello@example.com\n- GitHub：github.com/example"
}"###;
