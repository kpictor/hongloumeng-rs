use hongloumeng_rs::{生成电子书, 生成离线阅读器, 程高百二十回};
use std::process::Command;

fn run_bin(args: &[&str]) -> String {
    let bin = env!("CARGO_BIN_EXE_hongloumeng-rs");
    let out = Command::new(bin)
        .args(args)
        .output()
        .expect("failed to execute hongloumeng-rs binary");
    assert!(
        out.status.success(),
        "CLI {:?} failed: stderr={}",
        args,
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8(out.stdout).expect("CLI stdout must be UTF-8")
}

#[test]
fn test_epub_binary_structure() {
    let bytes = 生成电子书(程高百二十回);
    assert!(bytes.starts_with(b"PK\x03\x04"), "EPUB must start with ZIP local header");
    let text_lossy = String::from_utf8_lossy(&bytes);
    for required in [
        "mimetype",
        "application/epub+zip",
        "META-INF/container.xml",
        "OEBPS/content.opf",
        "OEBPS/nav.xhtml",
        "OEBPS/cover.svg",
        "OEBPS/ch001.xhtml",
        "OEBPS/ch120.xhtml",
        "OEBPS/appendix.xhtml",
    ] {
        assert!(text_lossy.contains(required), "EPUB missing {}", required);
    }
    let method = u16::from_le_bytes([bytes[8], bytes[9]]);
    let name_len = u16::from_le_bytes([bytes[26], bytes[27]]) as usize;
    let extra_len = u16::from_le_bytes([bytes[28], bytes[29]]);
    assert_eq!(method, 0);
    assert_eq!(extra_len, 0);
    assert_eq!(&bytes[30..30 + name_len], b"mimetype");
    assert_eq!(&bytes[30 + name_len..30 + name_len + 20], b"application/epub+zip");
}

#[test]
fn test_html_atlas_contains_all_views_and_json() {
    let html = 生成离线阅读器(程高百二十回);
    assert!(html.contains(r#"<script id="hlm-data" type="application/json">"#));
    for view in [
        "panel-audit",
        "panel-trials",
        "panel-people",
        "panel-tokens",
        "panel-threads",
        "panel-snapshots",
        "panel-reader",
        "红楼考辨",
        "形式化审计",
        "反事实推演",
        "人物谱系",
        "信物考据",
        "因果脉络",
        "逐回状态",
    ] {
        assert!(html.contains(view), "HTML missing {}", view);
    }
}

#[test]
fn test_scholarly_register_no_colloquialisms_or_emojis() {
    let readme = include_str!("../README.md");
    let html = 生成离线阅读器(程高百二十回);
    let forbidden = [
        "穿帮",
        "打架",
        "八卦",
        "第一性原理",
        "销账",
        "绝不在",
        "绝不于",
        "先验冲突",
        "先验矛盾",
        "人工嵌入",
        "特殊开关",
        "无需手工",
        "纯客观",
        "📊",
        "🧪",
        "👥",
        "💎",
        "🧵",
        "🧭",
        "📖",
        "✅",
        "❌",
        "⚡",
    ];
    for term in forbidden {
        assert!(!readme.contains(term), "README.md contains informal term/emoji: {}", term);
        assert!(!html.contains(term), "HTML contains informal term/emoji: {}", term);
    }
}

#[test]
fn test_cli_subcommands() {
    assert!(run_bin(&["cheng-gao"]).contains("运行期自动检出之状态抵牾（共 3 处）"));
    assert!(run_bin(&["strict"]).contains("STRICT FAIL"));
    assert!(run_bin(&["verify"]).contains("120 回"));
    assert!(run_bin(&["read", "1..3"]).contains("第3回"));
    assert!(run_bin(&["27"]).contains("葬花吟"));
    assert!(run_bin(&["trace", "97"]).contains("焚毁(信物::黛玉诗稿, 人物::黛玉)"));
    assert!(run_bin(&["find", "金麒麟"]).contains("共检索到"));
    assert!(run_bin(&["find", "芭蕉"]).contains("未检索到") || run_bin(&["find", "芭蕉"]).contains("共检索到"));
    assert!(run_bin(&["person", "黛玉"]).contains("人物档案：黛玉"));
    assert!(run_bin(&["state", "80"]).contains("第 80 回末世界状态快照"));
    assert!(run_bin(&["omit", "34.1.2"]).contains("信物所有权冲突"));
    assert!(run_bin(&["panci"]).contains("违谶"));
    assert!(run_bin(&["threads", "麒麟"]).contains("悬置"));
    assert!(run_bin(&["transfers", "旧帕"]).contains("旧帕二方"));
    assert!(run_bin(&["toc"]).lines().count() == 120);
}
