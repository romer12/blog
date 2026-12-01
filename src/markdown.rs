use comrak::{Arena, Options};
use serde::Serialize;
use syntect::html::{ClassStyle, ClassedHTMLGenerator};
use syntect::parsing::SyntaxSet;
use syntect::util::LinesWithEndings;

#[derive(Clone, Debug, Serialize)]
pub struct TocItem {
    pub id: String,
    pub level: u8,
    pub text: String,
}

#[derive(Clone, Debug)]
pub struct Rendered {
    pub html: String,
    pub toc: Vec<TocItem>,
}

pub struct Markdown {
    syntax_set: SyntaxSet,
}

impl Markdown {
    pub fn new() -> Self {
        Self {
            syntax_set: SyntaxSet::load_defaults_newlines(),
        }
    }

    /// 与 build-site.mjs 的 renderContent 等价：html:false / linkify / typographer，
    /// 标题注入 md-heading-N 并收集目录，代码块包裹 code-block + hljs class。
    pub fn render(&self, source: &str) -> Rendered {
        let arena = Arena::new();
        let mut options = Options::default();
        options.extension.strikethrough = true;
        options.extension.table = true;
        options.extension.autolink = true;
        options.render.escape = true;
        options.render.hardbreaks = false;
        let root = comrak::parse_document(&arena, source, &options);
        let mut html = String::new();
        comrak::format_html(root, &options, &mut html).ok();
        let html = self.highlight_code_blocks(&html);
        let (html, toc) = inject_heading_ids(&html);
        Rendered { html, toc }
    }

    fn highlight_code_blocks(&self, html: &str) -> String {
        let marker = "<pre><code class=\"language-";
        let mut out = String::with_capacity(html.len() + 256);
        let mut cursor = 0;
        while let Some(found) = html[cursor..].find(marker) {
            let start = cursor + found;
            let lang_start = start + marker.len();
            let Some(quote) = html[lang_start..].find('"') else { break };
            let lang_end = lang_start + quote;
            let lang = &html[lang_start..lang_end];
            let Some(code_start_rel) = html[lang_end..].find('>') else { break };
            let code_start = lang_end + code_start_rel + 1;
            let Some(code_end_rel) = html[code_start..].find("</code></pre>") else { break };
            let code_end = code_start + code_end_rel;
            out.push_str(&html[cursor..start]);
            let source = decode_entities(&html[code_start..code_end]);
            let language = lang.split_whitespace().next().unwrap_or("text");
            let highlighted = self.highlight(&source, language);
            out.push_str(&format!(
                "<div class=\"code-block\" data-language=\"{}\"><pre><code class=\"hljs\">{}</code></pre></div>",
                escape_lang(language),
                highlighted
            ));
            cursor = code_end + "</code></pre>".len();
        }
        out.push_str(&html[cursor..]);
        out
    }

    fn highlight(&self, source: &str, language: &str) -> String {
        let syntax = self
            .syntax_set
            .find_syntax_by_token(language)
            .or_else(|| self.syntax_set.find_syntax_by_extension(language))
            .unwrap_or_else(|| self.syntax_set.find_syntax_plain_text());
        let mut generator = ClassedHTMLGenerator::new_with_class_style(
            syntax,
            &self.syntax_set,
            ClassStyle::SpacedPrefixed { prefix: "hljs-" },
        );
        let mut html = String::new();
        for line in LinesWithEndings::from(source) {
            if generator.parse_html_for_line_which_includes_newline(line).is_err() {
                return crate::util::esc(source);
            }
        }
        html.push_str(&generator.finalize());
        // syntect 的 finalize 末尾可能带换行，pre 中多余一行无碍，去掉更接近 markdown-it。
        while html.ends_with('\n') {
            html.pop();
        }
        html
    }
}

fn inject_heading_ids(html: &str) -> (String, Vec<TocItem>) {
    let mut out = String::with_capacity(html.len() + 128);
    let mut toc = Vec::new();
    let mut cursor = 0;
    let mut counter = 0usize;
    while let Some(rel) = html[cursor..].find("<h") {
        let start = cursor + rel;
        let bytes = html.as_bytes();
        if start + 3 >= bytes.len() || !(b'1'..=b'6').contains(&bytes[start + 2]) || bytes[start + 3] != b'>' {
            out.push_str(&html[cursor..start + 2]);
            cursor = start + 2;
            continue;
        }
        let level = bytes[start + 2] - b'0';
        let close = format!("</h{}>", level);
        let Some(end_rel) = html[start + 4..].find(&close) else { break };
        let inner_end = start + 4 + end_rel;
        out.push_str(&html[cursor..start]);
        counter += 1;
        let id = format!("md-heading-{}", counter);
        out.push_str(&format!("<h{} id=\"{}\">", level, id));
        let inner = &html[start + 4..inner_end];
        out.push_str(inner);
        out.push_str(&close);
        let text = strip_tags(inner).trim().to_string();
        toc.push(TocItem {
            id,
            level,
            text,
        });
        cursor = inner_end + close.len();
    }
    out.push_str(&html[cursor..]);
    (out, toc)
}

fn strip_tags(s: &str) -> String {
    let mut out = String::new();
    let mut inside = false;
    for ch in s.chars() {
        match ch {
            '<' => inside = true,
            '>' => inside = false,
            _ if !inside => out.push(ch),
            _ => {}
        }
    }
    decode_entities(&out)
}

fn decode_entities(s: &str) -> String {
    s.replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&#39;", "'")
        .replace("&#x27;", "'")
        .replace("&amp;", "&")
}

fn escape_lang(s: &str) -> String {
    crate::util::esc_attr(s)
}
