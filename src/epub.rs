//! 零外部依赖 EPUB 3 电子书生成器（纯 Rust `std` 实现 ZIP Store + CRC-32）

use crate::audit::{审计模式, 运行审计};
use crate::index::全书统计;
use crate::state::回目;

fn xml_esc(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&apos;")
}

fn crc32(data: &[u8]) -> u32 {
    let mut crc: u32 = 0xFFFF_FFFF;
    for &byte in data {
        crc ^= u32::from(byte);
        for _ in 0..8 {
            let mask = (crc & 1).wrapping_neg();
            crc = (crc >> 1) ^ (0xEDB8_8320 & mask);
        }
    }
    !crc
}

struct ZipEntry {
    name: String,
    crc: u32,
    size: u32,
    offset: u32,
    utf8: bool,
}

struct ZipWriter {
    buf: Vec<u8>,
    entries: Vec<ZipEntry>,
}

impl ZipWriter {
    fn new() -> Self {
        Self {
            buf: Vec::new(),
            entries: Vec::new(),
        }
    }

    fn add_file(&mut self, name: &str, data: &[u8], utf8: bool) {
        let offset = self.buf.len() as u32;
        let size = data.len() as u32;
        let crc = crc32(data);
        let flag: u16 = if utf8 { 0x0800 } else { 0 };
        let name_bytes = name.as_bytes();

        // Local file header (method 0 = Store, zero extra field)
        self.buf.extend_from_slice(&0x0403_4B50u32.to_le_bytes());
        self.buf.extend_from_slice(&20u16.to_le_bytes());
        self.buf.extend_from_slice(&flag.to_le_bytes());
        self.buf.extend_from_slice(&0u16.to_le_bytes()); // store
        self.buf.extend_from_slice(&0u16.to_le_bytes()); // mod time
        self.buf.extend_from_slice(&0x5421u16.to_le_bytes()); // mod date
        self.buf.extend_from_slice(&crc.to_le_bytes());
        self.buf.extend_from_slice(&size.to_le_bytes());
        self.buf.extend_from_slice(&size.to_le_bytes());
        self.buf.extend_from_slice(&(name_bytes.len() as u16).to_le_bytes());
        self.buf.extend_from_slice(&0u16.to_le_bytes()); // extra len
        self.buf.extend_from_slice(name_bytes);
        self.buf.extend_from_slice(data);

        self.entries.push(ZipEntry {
            name: name.to_string(),
            crc,
            size,
            offset,
            utf8,
        });
    }

    fn finish(mut self) -> Vec<u8> {
        let cd_offset = self.buf.len() as u32;
        for entry in &self.entries {
            let flag: u16 = if entry.utf8 { 0x0800 } else { 0 };
            let name_bytes = entry.name.as_bytes();
            self.buf.extend_from_slice(&0x0201_4B50u32.to_le_bytes());
            self.buf.extend_from_slice(&20u16.to_le_bytes()); // version made by
            self.buf.extend_from_slice(&20u16.to_le_bytes()); // version needed
            self.buf.extend_from_slice(&flag.to_le_bytes());
            self.buf.extend_from_slice(&0u16.to_le_bytes()); // store
            self.buf.extend_from_slice(&0u16.to_le_bytes()); // mod time
            self.buf.extend_from_slice(&0x5421u16.to_le_bytes()); // mod date
            self.buf.extend_from_slice(&entry.crc.to_le_bytes());
            self.buf.extend_from_slice(&entry.size.to_le_bytes());
            self.buf.extend_from_slice(&entry.size.to_le_bytes());
            self.buf.extend_from_slice(&(name_bytes.len() as u16).to_le_bytes());
            self.buf.extend_from_slice(&0u16.to_le_bytes()); // extra len
            self.buf.extend_from_slice(&0u16.to_le_bytes()); // comment len
            self.buf.extend_from_slice(&0u16.to_le_bytes()); // disk number
            self.buf.extend_from_slice(&0u16.to_le_bytes()); // internal attrs
            self.buf.extend_from_slice(&0u32.to_le_bytes()); // external attrs
            self.buf.extend_from_slice(&entry.offset.to_le_bytes());
            self.buf.extend_from_slice(name_bytes);
        }
        let cd_size = (self.buf.len() as u32) - cd_offset;
        let count = self.entries.len() as u16;

        // End of central directory
        self.buf.extend_from_slice(&0x0605_4B50u32.to_le_bytes());
        self.buf.extend_from_slice(&0u16.to_le_bytes());
        self.buf.extend_from_slice(&0u16.to_le_bytes());
        self.buf.extend_from_slice(&count.to_le_bytes());
        self.buf.extend_from_slice(&count.to_le_bytes());
        self.buf.extend_from_slice(&cd_size.to_le_bytes());
        self.buf.extend_from_slice(&cd_offset.to_le_bytes());
        self.buf.extend_from_slice(&0u16.to_le_bytes());
        self.buf
    }
}

const STYLE_CSS: &str = r#"body {
  font-family: "Songti SC", "STSong", "Noto Serif CJK SC", Georgia, serif;
  line-height: 1.85;
  color: #241e1a;
  background: #fbf8f3;
  margin: 0 auto;
  padding: 1.2em;
  max-width: 42em;
}
h1, h2, h3 {
  color: #8b2626;
  font-weight: 600;
  line-height: 1.35;
}
h1 { font-size: 1.55em; border-bottom: 1px solid #d9cbb8; padding-bottom: 0.4em; }
h2 { font-size: 1.2em; margin-top: 1.4em; }
.badge {
  display: inline-block;
  font-size: 0.78em;
  padding: 0.12em 0.55em;
  border-radius: 999px;
  border: 1px solid #c9b59c;
  color: #6b5344;
  margin-bottom: 0.8em;
}
.badge.back40 {
  border-color: #c58b8b;
  color: #8b2626;
  background: #f9efef;
}
.prose { text-indent: 2em; margin: 0.6em 0 1em; }
pre.events {
  background: #f3ede2;
  border-left: 3px solid #8b2626;
  padding: 0.7em 0.9em;
  font-size: 0.82em;
  line-height: 1.55;
  white-space: pre-wrap;
  word-break: break-word;
  font-family: ui-monospace, Menlo, Consolas, monospace;
}
table { width: 100%; border-collapse: collapse; font-size: 0.86em; margin: 0.8em 0 1.4em; }
th, td { border: 1px solid #d9cbb8; padding: 0.45em 0.55em; text-align: left; vertical-align: top; }
th { background: #f3ede2; color: #5b4636; }
.ok { color: #22663f; font-weight: bold; }
.err { color: #9b2c2c; font-weight: bold; }
.cover { text-align: center; padding: 1em 0; }
.cover img { max-width: 100%; height: auto; }
"#;

const COVER_SVG: &str = r##"<?xml version="1.0" encoding="UTF-8"?>
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 800 1200" width="800" height="1200">
  <rect width="800" height="1200" fill="#f7f1e5"/>
  <rect x="44" y="44" width="712" height="1112" fill="none" stroke="#8b2626" stroke-width="6"/>
  <rect x="64" y="64" width="672" height="1072" fill="none" stroke="#b89150" stroke-width="2"/>
  <rect x="330" y="150" width="140" height="460" rx="8" fill="#fbf7ef" stroke="#8b2626" stroke-width="3"/>
  <text x="400" y="255" text-anchor="middle" font-family="Songti SC, STSong, serif" font-size="84" fill="#8b2626" font-weight="bold">紅</text>
  <text x="400" y="365" text-anchor="middle" font-family="Songti SC, STSong, serif" font-size="84" fill="#8b2626" font-weight="bold">樓</text>
  <text x="400" y="475" text-anchor="middle" font-family="Songti SC, STSong, serif" font-size="84" fill="#8b2626" font-weight="bold">夢</text>
  <text x="400" y="565" text-anchor="middle" font-family="ui-monospace, Menlo, monospace" font-size="24" fill="#6d5642">RUST</text>
  <line x1="210" y1="710" x2="590" y2="710" stroke="#b89150" stroke-width="2"/>
  <text x="400" y="790" text-anchor="middle" font-family="Songti SC, STSong, serif" font-size="34" fill="#2b211a">百二十回形式化叙事文本</text>
  <text x="400" y="852" text-anchor="middle" font-family="Songti SC, STSong, serif" font-size="24" fill="#6d5642">形式化叙事状态机 · 因果与判词契约验证</text>
  <text x="400" y="916" text-anchor="middle" font-family="Songti SC, STSong, serif" font-size="20" fill="#8b2626">零外部依赖 · EPUB 3</text>
  <rect x="348" y="990" width="104" height="54" rx="4" fill="#8b2626"/>
  <text x="400" y="1026" text-anchor="middle" font-family="Songti SC, STSong, serif" font-size="24" fill="#fbf7ef">红楼考辨</text>
</svg>
"##;

fn xhtml_wrap(title: &str, body: &str) -> String {
    format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE html>
<html xmlns="http://www.w3.org/1999/xhtml" xmlns:epub="http://www.idpf.org/2007/ops" xml:lang="zh-CN" lang="zh-CN">
<head>
<meta charset="utf-8"/>
<title>{}</title>
<link rel="stylesheet" type="text/css" href="style.css"/>
</head>
<body>
{}
</body>
</html>
"#,
        xml_esc(title),
        body
    )
}

/// 生成符合 EPUB 3.0 规范的电子书二进制字节流
pub fn 生成电子书(volumes: &[&[回目]]) -> Vec<u8> {
    let report = 运行审计(volumes, 审计模式::CollectChengGao, None);
    let (ch_count, scene_count, ev_count, char_count) = 全书统计(volumes);
    let mut zip = ZipWriter::new();

    // 1. mimetype MUST be first, uncompressed, no extra field
    zip.add_file("mimetype", b"application/epub+zip", false);

    // 2. META-INF/container.xml
    let container = r#"<?xml version="1.0" encoding="UTF-8"?>
<container version="1.0" xmlns="urn:oasis:names:tc:opendocument:xmlns:container">
  <rootfiles>
    <rootfile full-path="OEBPS/content.opf" media-type="application/oebps-package+xml"/>
  </rootfiles>
</container>
"#;
    zip.add_file("META-INF/container.xml", container.as_bytes(), true);

    // 3. Static resources
    zip.add_file("OEBPS/style.css", STYLE_CSS.as_bytes(), true);
    zip.add_file("OEBPS/cover.svg", COVER_SVG.as_bytes(), true);

    let cover_body = format!(
        r#"<div class="cover"><img src="cover.svg" alt="红楼梦 Rust 封面"/><p>{ch_count} 回 · {scene_count} 幕 · {ev_count} 条客观事件 · 正文 {char_count} 字符</p></div>"#
    );
    zip.add_file(
        "OEBPS/cover.xhtml",
        xhtml_wrap("封面 · 红楼梦 Rust", &cover_body).as_bytes(),
        true,
    );

    // 4. Chapters 1..=120
    let mut manifest_items = String::new();
    let mut spine_items = String::new();
    let mut nav_items = String::new();

    nav_items.push_str("<li><a href=\"cover.xhtml\">封面</a></li>\n");
    for vol in volumes {
        for ch in *vol {
            let file = format!("ch{:03}.xhtml", ch.回次);
            let id = format!("ch{:03}", ch.回次);
            let is_back = ch.回次 > 80;
            let badge = if is_back {
                "<span class=\"badge back40\">后四十回 · 程高续书</span>"
            } else {
                "<span class=\"badge\">前八十回 · 曹雪芹原笔</span>"
            };
            let mut body = format!(
                "<h1>第{}回　{}</h1>\n{}\n",
                ch.回次,
                xml_esc(ch.标题),
                badge
            );
            for (si, scene) in ch.幕列.iter().enumerate() {
                body.push_str(&format!(
                    "<h2>第{}幕 · {}</h2>\n<p class=\"prose\">{}</p>\n<pre class=\"events\">",
                    si + 1,
                    xml_esc(scene.标题),
                    xml_esc(scene.正文)
                ));
                for (ei, src) in scene.源码列.iter().enumerate() {
                    body.push_str(&format!("{}. {}\n", ei + 1, xml_esc(src)));
                }
                body.push_str("</pre>\n");
            }
            let title = format!("第{}回 {}", ch.回次, ch.标题);
            zip.add_file(
                &format!("OEBPS/{}", file),
                xhtml_wrap(&title, &body).as_bytes(),
                true,
            );
            manifest_items.push_str(&format!(
                "    <item id=\"{}\" href=\"{}\" media-type=\"application/xhtml+xml\"/>\n",
                id, file
            ));
            spine_items.push_str(&format!("    <itemref idref=\"{}\"/>\n", id));
            nav_items.push_str(&format!(
                "<li><a href=\"{}\">第{:03}回　{}</a></li>\n",
                file,
                ch.回次,
                xml_esc(ch.标题)
            ));
        }
    }
    nav_items.push_str("<li><a href=\"appendix.xhtml\">附录：因果审计与信物流转总表</a></li>\n");

    // 5. Appendix (Conflicts, 判词, Causal threads, Token transfers)
    let mut app_body = String::from("<h1>附录：全书形式化审计与索引</h1>\n");
    app_body.push_str(&format!(
        "<p>全书共 {} 回、{} 幕、{} 条客观事件、正文 {} 字符（含标点）。</p>\n",
        ch_count, scene_count, ev_count, char_count
    ));

    app_body.push_str("<h2>一、运行期自动检出之状态抵牾</h2>\n<table><tr><th>回次</th><th>类别</th><th>触发事件</th><th>状态机判定</th></tr>");
    for c in &report.运行期冲突 {
        app_body.push_str(&format!(
            "<tr><td><a href=\"ch{:03}.xhtml\">第{}回</a></td><td>{}</td><td><code>{}</code></td><td>{}</td></tr>",
            c.回次,
            c.回次,
            xml_esc(c.类别),
            xml_esc(&c.源码),
            xml_esc(&c.原因)
        ));
    }
    app_body.push_str("</table>\n");

    app_body.push_str("<h2>二、第五回判词契约合卷核验</h2>\n<table><tr><th>判词</th><th>判定</th><th>核验依据</th></tr>");
    for p in &report.判词核验 {
        let badge = if p.通过 {
            "<span class=\"ok\">验谶</span>"
        } else {
            "<span class=\"err\">违谶</span>"
        };
        app_body.push_str(&format!(
            "<tr><td>{}</td><td>{}</td><td>{}</td></tr>",
            xml_esc(&format!("{}", p.判词)),
            badge,
            xml_esc(&p.机器判定说明)
        ));
    }
    app_body.push_str("</table>\n");

    app_body.push_str("<h2>三、因果脉络总表（悬置与收束）</h2>\n<table><tr><th>起因回</th><th>因果名称</th><th>状态</th></tr>");
    for r in report.终态.因果账.values() {
        let st = match r.了结回 {
            Some(end) => format!("第{}回收束：{}", end, xml_esc(r.结语.unwrap_or(""))),
            None => format!("<span class=\"err\">悬置未竟</span>（推进 {} 次）", r.推进次数),
        };
        app_body.push_str(&format!(
            "<tr><td><a href=\"ch{:03}.xhtml\">第{}回</a></td><td>{}</td><td>{}</td></tr>",
            r.起因回,
            r.起因回,
            xml_esc(r.名称),
            st
        ));
    }
    app_body.push_str("</table>\n");

    app_body.push_str("<h2>四、信物流转考据总表</h2>\n<table><tr><th>回次</th><th>信物</th><th>流转说明</th></tr>");
    for log in &report.终态.流转日志 {
        app_body.push_str(&format!(
            "<tr><td><a href=\"ch{:03}.xhtml\">第{}回</a></td><td>{}</td><td>{}</td></tr>",
            log.回次,
            log.回次,
            xml_esc(&format!("{}", log.信物)),
            xml_esc(&log.说明)
        ));
    }
    app_body.push_str("</table>\n");

    zip.add_file(
        "OEBPS/appendix.xhtml",
        xhtml_wrap("附录：因果审计与索引", &app_body).as_bytes(),
        true,
    );

    // 6. nav.xhtml
    let nav_body = format!(
        r#"<nav epub:type="toc" id="toc">
<h1>目录</h1>
<ol>
{nav_items}</ol>
</nav>"#
    );
    zip.add_file(
        "OEBPS/nav.xhtml",
        xhtml_wrap("目录 · 红楼梦 Rust", &nav_body).as_bytes(),
        true,
    );

    // 7. content.opf
    let opf = format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<package xmlns="http://www.idpf.org/2007/opf" version="3.0" unique-identifier="uid" xml:lang="zh-CN">
  <metadata xmlns:dc="http://purl.org/dc/elements/1.1/">
    <dc:identifier id="uid">urn:uuid:5b79f8d0-0a3c-4e11-94c6-120c0de00001</dc:identifier>
    <dc:title>红楼梦 · 百二十回形式化叙事文本与审计</dc:title>
    <dc:language>zh-CN</dc:language>
    <dc:creator>hongloumeng-rs</dc:creator>
    <dc:description>《红楼梦》百二十回形式化叙事状态机：因果连续性、纪年锚点与判词契约验证系统</dc:description>
    <meta property="dcterms:modified">2026-12-21T12:00:00Z</meta>
  </metadata>
  <manifest>
    <item id="nav" href="nav.xhtml" media-type="application/xhtml+xml" properties="nav"/>
    <item id="style" href="style.css" media-type="text/css"/>
    <item id="cover-svg" href="cover.svg" media-type="image/svg+xml" properties="cover-image"/>
    <item id="cover" href="cover.xhtml" media-type="application/xhtml+xml"/>
{manifest_items}    <item id="appendix" href="appendix.xhtml" media-type="application/xhtml+xml"/>
  </manifest>
  <spine>
    <itemref idref="cover"/>
{spine_items}    <itemref idref="appendix"/>
  </spine>
</package>
"#
    );
    zip.add_file("OEBPS/content.opf", opf.as_bytes(), true);

    zip.finish()
}
