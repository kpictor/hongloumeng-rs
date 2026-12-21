//! 零外部依赖单文件离线交互 HTML 阅读与「红楼演算」图谱生成器

use crate::audit::{审计模式, 生成逐回快照, 试演单步, 运行审计};
use crate::index::{全书统计, 构建人物档案};
use crate::state::{人物, 回目, 状态, 全部信物};
use std::collections::BTreeMap;

fn esc(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}

fn json_str(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    let chars: Vec<char> = s.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        let ch = chars[i];
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            '\u{08}' => out.push_str("\\b"),
            '\u{0C}' => out.push_str("\\f"),
            '<' if i + 1 < chars.len() && chars[i + 1] == '/' => {
                out.push_str("<\\/");
                i += 1;
            }
            c if (c as u32) < 0x20 => {
                out.push_str(&format!("\\u{:04x}", c as u32));
            }
            c => out.push(c),
        }
        i += 1;
    }
    out.push('"');
    out
}

pub fn 生成离线阅读器(volumes: &[&[回目]]) -> String {
    let report = 运行审计(volumes, 审计模式::CollectChengGao, None);
    let (ch_n, sc_n, ev_n, char_n) = 全书统计(volumes);
    let snapshots = 生成逐回快照(volumes);
    let profiles = 构建人物档案(volumes, &report);

    let closed = report.终态.已结因果列表();
    let dangling = report.终态.未了因果列表();
    let panci_ok = report.判词核验.iter().filter(|p| p.通过).count();
    let panci_fail = report.判词核验.len() - panci_ok;

    let presets: &[(&str, &str)] = &[
        ("34.1.2", "删去第34回 · 宝玉赠旧帕二方（黛玉焚稿穿帮）"),
        ("3.1.5", "删去第3回 · 黛玉初见落泪（泪债守恒冲突）"),
        ("94.1.2", "删去第94回 · 宝玉遗失通灵玉（第116回寻回穿帮）"),
        ("66.1.2", "删去第66回 · 柳湘莲赠鸳鸯剑（自刎动用冲突）"),
        ("2.1.3", "删去第2回 · 宝玉立誓厌恶仕途（消除第119回冲突）"),
        ("62.1.2", "删去第62回 · 黛玉二月十二生辰锚点（消除第85回冲突）"),
        ("28.1.3", "删去第28回 · 宝玉转赠茜香罗汗巾（第120回动用冲突）"),
        ("6.1.3", "删去第6回 · 刘姥姥一进伏巧姐恩缘（消除起因致无因而结）"),
    ];

    // --- Build embedded JSON payload ---
    let mut json = String::with_capacity(262_144);
    json.push('{');

    // stats
    json.push_str(&format!(
        "\"stats\":{{\"chapters\":{},\"scenes\":{},\"events\":{},\"chars\":{},\"closed\":{},\"dangling\":{},\"conflicts\":{},\"panciOk\":{},\"panciFail\":{},\"characters\":{},\"tokens\":{}}},",
        ch_n,
        sc_n,
        ev_n,
        char_n,
        closed.len(),
        dangling.len(),
        report.运行期冲突.len(),
        panci_ok,
        panci_fail,
        profiles.len(),
        全部信物.len()
    ));

    // presets
    json.push_str("\"presets\":[");
    for (idx, (k, label)) in presets.iter().enumerate() {
        if idx > 0 {
            json.push(',');
        }
        json.push_str(&format!(
            "{{\"key\":{},\"label\":{}}}",
            json_str(k),
            json_str(label)
        ));
    }
    json.push_str("],");

    // conflicts
    json.push_str("\"conflicts\":[");
    for (idx, c) in report.运行期冲突.iter().enumerate() {
        if idx > 0 {
            json.push(',');
        }
        json.push_str(&format!(
            "{{\"ch\":{},\"sc\":{},\"ev\":{},\"cat\":{},\"src\":{},\"reason\":{}}}",
            c.回次,
            c.幕号,
            c.指令号,
            json_str(c.类别),
            json_str(&c.源码),
            json_str(&c.原因)
        ));
    }
    json.push_str("],");

    // panci
    json.push_str("\"panci\":[");
    for (idx, p) in report.判词核验.iter().enumerate() {
        if idx > 0 {
            json.push(',');
        }
        json.push_str(&format!(
            "{{\"name\":{},\"ch\":{},\"contract\":{},\"ok\":{},\"msg\":{}}}",
            json_str(&format!("{}", p.判词)),
            p.设谶回,
            json_str(p.契约原文),
            if p.通过 { "true" } else { "false" },
            json_str(&p.机器判定说明)
        ));
    }
    json.push_str("],");

    // dangling
    json.push_str("\"dangling\":[");
    for (idx, d) in dangling.iter().enumerate() {
        if idx > 0 {
            json.push(',');
        }
        json.push_str(&format!(
            "{{\"name\":{},\"start\":{},\"pushes\":{}}}",
            json_str(d.名称),
            d.起因回,
            d.推进次数
        ));
    }
    json.push_str("],");

    // closed
    json.push_str("\"closed\":[");
    for (idx, r) in closed.iter().enumerate() {
        if idx > 0 {
            json.push(',');
        }
        json.push_str(&format!(
            "{{\"name\":{},\"start\":{},\"end\":{},\"pushes\":{},\"closing\":{}}}",
            json_str(r.名称),
            r.起因回,
            r.了结回.unwrap_or(120),
            r.推进次数,
            json_str(r.结语.unwrap_or(""))
        ));
    }
    json.push_str("],");

    // chapters + precomputed trials map for every single event
    let mut trials_json = String::with_capacity(65_536);
    trials_json.push('{');
    let mut first_trial = true;

    json.push_str("\"chapters\":[");
    let mut first_ch = true;
    for vol in volumes {
        for ch in *vol {
            if !first_ch {
                json.push(',');
            }
            first_ch = false;
            json.push_str(&format!(
                "{{\"ch\":{},\"title\":{},\"part\":{},\"scenes\":[",
                ch.回次,
                json_str(ch.标题),
                json_str(if ch.回次 <= 80 { "前八十回" } else { "后四十回" })
            ));
            for (si, scene) in ch.幕列.iter().enumerate() {
                if si > 0 {
                    json.push(',');
                }
                json.push_str(&format!(
                    "{{\"title\":{},\"prose\":{},\"events\":[",
                    json_str(scene.标题),
                    json_str(scene.正文)
                ));
                for (ei, &src) in scene.源码列.iter().enumerate() {
                    if ei > 0 {
                        json.push(',');
                    }
                    let key = format!("{}.{}.{}", ch.回次, si + 1, ei + 1);
                    json.push_str(&format!(
                        "{{\"i\":{},\"key\":{},\"src\":{}}}",
                        ei + 1,
                        json_str(&key),
                        json_str(src)
                    ));

                    let diff = 试演单步(volumes, &report, (ch.回次, si + 1, ei + 1));
                    let changed = !diff.新增冲突.is_empty()
                        || !diff.消除冲突.is_empty()
                        || !diff.判词变化.is_empty()
                        || !diff.新增断头因果.is_empty()
                        || !diff.消除断头因果.is_empty()
                        || diff.泪债余额 != report.终态.泪债余额;
                    if !first_trial {
                        trials_json.push(',');
                    }
                    first_trial = false;
                    trials_json.push_str(&format!(
                        "{}:{{\"c\":{},\"t\":{},\"s\":{}",
                        json_str(&key),
                        if changed { "true" } else { "false" },
                        diff.泪债余额,
                        json_str(&diff.结论摘要)
                    ));
                    if !diff.新增冲突.is_empty() {
                        trials_json.push_str(",\"add\":[");
                        for (ci, c) in diff.新增冲突.iter().enumerate() {
                            if ci > 0 {
                                trials_json.push(',');
                            }
                            trials_json.push_str(&format!(
                                "{{\"ch\":{},\"cat\":{},\"src\":{},\"r\":{}}}",
                                c.回次,
                                json_str(c.类别),
                                json_str(&c.源码),
                                json_str(&c.原因)
                            ));
                        }
                        trials_json.push(']');
                    }
                    if !diff.消除冲突.is_empty() {
                        trials_json.push_str(",\"rem\":[");
                        for (ci, c) in diff.消除冲突.iter().enumerate() {
                            if ci > 0 {
                                trials_json.push(',');
                            }
                            trials_json.push_str(&format!(
                                "{{\"ch\":{},\"cat\":{},\"src\":{},\"r\":{}}}",
                                c.回次,
                                json_str(c.类别),
                                json_str(&c.源码),
                                json_str(&c.原因)
                            ));
                        }
                        trials_json.push(']');
                    }
                    if !diff.判词变化.is_empty() {
                        trials_json.push_str(",\"pc\":[");
                        for (pi, (p, b, t, msg)) in diff.判词变化.iter().enumerate() {
                            if pi > 0 {
                                trials_json.push(',');
                            }
                            trials_json.push_str(&format!(
                                "{{\"p\":{},\"b\":{},\"t\":{},\"m\":{}}}",
                                json_str(&format!("{p}")),
                                if *b { "true" } else { "false" },
                                if *t { "true" } else { "false" },
                                json_str(msg)
                            ));
                        }
                        trials_json.push(']');
                    }
                    if !diff.新增断头因果.is_empty() {
                        trials_json.push_str(",\"da\":[");
                        for (di, name) in diff.新增断头因果.iter().enumerate() {
                            if di > 0 {
                                trials_json.push(',');
                            }
                            trials_json.push_str(&json_str(name));
                        }
                        trials_json.push(']');
                    }
                    if !diff.消除断头因果.is_empty() {
                        trials_json.push_str(",\"dr\":[");
                        for (di, name) in diff.消除断头因果.iter().enumerate() {
                            if di > 0 {
                                trials_json.push(',');
                            }
                            trials_json.push_str(&json_str(name));
                        }
                        trials_json.push(']');
                    }
                    trials_json.push('}');
                }
                json.push_str("]}");
            }
            json.push_str("]}");
        }
    }
    json.push_str("],");
    trials_json.push('}');
    json.push_str("\"trials\":");
    json.push_str(&trials_json);
    json.push(',');

    // characters
    json.push_str("\"characters\":[");
    for (idx, p) in profiles.iter().enumerate() {
        if idx > 0 {
            json.push(',');
        }
        let place_json = match p.居所 {
            Some(pl) => json_str(&format!("{pl}")),
            None => "null".to_string(),
        };
        let death_json = match p.死因 {
            Some((ch, cause)) => format!("{{\"ch\":{},\"cause\":{}}}", ch, json_str(cause)),
            None => "null".to_string(),
        };
        json.push_str(&format!(
            "{{\"name\":{},\"status\":{},\"place\":{},\"death\":{},\"events\":{},\"chapters\":[",
            json_str(&format!("{}", p.人物)),
            json_str(&format!("{}", p.终态)),
            place_json,
            death_json,
            p.事件数
        ));
        for (ci, c) in p.出场回次.iter().enumerate() {
            if ci > 0 {
                json.push(',');
            }
            json.push_str(&c.to_string());
        }
        json.push_str("],\"vows\":[");
        for (vi, (ch, k, v)) in p.立誓.iter().enumerate() {
            if vi > 0 {
                json.push(',');
            }
            json.push_str(&format!(
                "{{\"ch\":{},\"k\":{},\"v\":{}}}",
                ch,
                json_str(k),
                json_str(v)
            ));
        }
        json.push_str("],\"deeds\":[");
        for (di, (ch, k, v)) in p.践行.iter().enumerate() {
            if di > 0 {
                json.push(',');
            }
            json.push_str(&format!(
                "{{\"ch\":{},\"k\":{},\"v\":{}}}",
                ch,
                json_str(k),
                json_str(v)
            ));
        }
        json.push_str("],\"tokens\":[");
        for (ti, item) in p.持有信物.iter().enumerate() {
            if ti > 0 {
                json.push(',');
            }
            json.push_str(&json_str(&format!("{item}")));
        }
        json.push_str("],\"transfers\":[");
        for (li, log) in p.相关流转.iter().enumerate() {
            if li > 0 {
                json.push(',');
            }
            json.push_str(&format!(
                "{{\"ch\":{},\"item\":{},\"desc\":{}}}",
                log.回次,
                json_str(&format!("{}", log.信物)),
                json_str(&log.说明)
            ));
        }
        json.push_str("]}");
    }
    json.push_str("],");

    // tokens
    json.push_str("\"tokens\":[");
    for (idx, &item) in 全部信物.iter().enumerate() {
        if idx > 0 {
            json.push(',');
        }
        let st_str = report
            .终态
            .信物账
            .get(&item)
            .map(|s| format!("{s}"))
            .unwrap_or_else(|| "未登记".to_string());
        json.push_str(&format!(
            "{{\"name\":{},\"state\":{},\"hops\":[",
            json_str(&format!("{item}")),
            json_str(&st_str)
        ));
        let mut first_hop = true;
        for log in &report.终态.流转日志 {
            if log.信物 == item {
                if !first_hop {
                    json.push(',');
                }
                first_hop = false;
                json.push_str(&format!(
                    "{{\"ch\":{},\"desc\":{}}}",
                    log.回次,
                    json_str(&log.说明)
                ));
            }
        }
        json.push_str("]}");
    }
    json.push_str("],");

    // snapshots (1..=120)
    json.push_str("\"snapshots\":[");
    for (idx, snap) in snapshots.iter().enumerate() {
        if idx > 0 {
            json.push(',');
        }
        let mut seen_people: std::collections::BTreeSet<人物> = std::collections::BTreeSet::new();
        for &p in snap.状态.居所账.keys() {
            seen_people.insert(p);
        }
        for &p in snap.状态.人物状态.keys() {
            seen_people.insert(p);
        }
        let mut counts: BTreeMap<String, usize> = BTreeMap::new();
        for p in seen_people {
            let st = *snap.状态.人物状态.get(&p).unwrap_or(&状态::在世);
            *counts.entry(format!("{st}")).or_insert(0) += 1;
        }
        json.push_str(&format!(
            "{{\"ch\":{},\"era\":{},\"tear\":{},\"counts\":{{",
            snap.回次,
            json_str(&format!("{}", snap.状态.当前世运)),
            snap.状态.泪债余额
        ));
        for (ci, (k, v)) in counts.iter().enumerate() {
            if ci > 0 {
                json.push(',');
            }
            json.push_str(&format!("{}:{}", json_str(k), v));
        }
        json.push_str("},\"tokens\":{");
        for (ti, (item, st)) in snap.状态.信物账.iter().enumerate() {
            if ti > 0 {
                json.push(',');
            }
            json.push_str(&format!(
                "{}:{}",
                json_str(&format!("{item}")),
                json_str(&format!("{st}"))
            ));
        }
        json.push_str("},\"pending\":[");
        for (pi, rec) in snap.状态.未了因果列表().iter().enumerate() {
            if pi > 0 {
                json.push(',');
            }
            json.push_str(&json_str(rec.名称));
        }
        json.push_str("]}");
    }
    json.push_str("]}");

    // --- Static fallback HTML (for no-JS browsers & sanity tests) ---
    let mut static_conflicts = String::new();
    for c in &report.运行期冲突 {
        static_conflicts.push_str(&format!(
            "<tr><td>第{}回</td><td>{}</td><td><code>{}</code></td><td>{}</td></tr>",
            c.回次,
            esc(c.类别),
            esc(&c.源码),
            esc(&c.原因)
        ));
    }
    let mut static_chapters = String::new();
    for vol in volumes {
        for ch in *vol {
            static_chapters.push_str(&format!(
                "<article id='static-c{}'><h3>第{}回　{}</h3>",
                ch.回次,
                ch.回次,
                esc(ch.标题)
            ));
            for (si, scene) in ch.幕列.iter().enumerate() {
                static_chapters.push_str(&format!(
                    "<p><strong>第{}幕 · {}</strong>：{}</p>",
                    si + 1,
                    esc(scene.标题),
                    esc(scene.正文)
                ));
            }
            static_chapters.push_str("</article>\n");
        }
    }

    format!(
        r##"<!DOCTYPE html>
<html lang="zh-CN">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1">
<title>红楼演算 · Rust 百二十回可执行章回与因果审计</title>
<style>
:root {{
  --bg:#f8f3ea;
  --bg-elev:#fffdf9;
  --sidebar:#f1eadf;
  --ink:#241c17;
  --muted:#6d6057;
  --accent:#922424;
  --accent-soft:#f8eaea;
  --gold:#a97c38;
  --ok:#1f6841;
  --ok-soft:#e8f4ed;
  --border:#dfd3c2;
  --code:#f3ece1;
  --shadow:0 6px 20px rgba(42,26,18,0.06);
}}
html[data-theme="sepia"] {{
  --bg:#f0e7d4; --bg-elev:#f8f1e2; --sidebar:#e7dbc3; --ink:#2d2217;
  --muted:#665441; --border:#d4c3a3; --code:#e8dcc5;
}}
html[data-theme="dark"] {{
  --bg:#181412; --bg-elev:#211c19; --sidebar:#14110f; --ink:#ede3d8;
  --muted:#a69688; --accent:#e07070; --accent-soft:#381f1f; --gold:#d6b06b;
  --ok:#69c18f; --ok-soft:#1b3025; --border:#352c27; --code:#28211d;
  --shadow:0 6px 24px rgba(0,0,0,0.35);
}}
* {{ box-sizing:border-box; }}
body {{
  margin:0;
  font-family:"Songti SC","STSong","PingFang SC",-apple-system,BlinkMacSystemFont,Georgia,serif;
  background:var(--bg);
  color:var(--ink);
  min-height:100vh;
}}
a {{ color:var(--accent); text-decoration:none; }}
a:hover {{ text-decoration:underline; }}
button, input, select {{ font-family:inherit; }}
.topbar {{
  position:sticky; top:0; z-index:40;
  display:flex; align-items:center; justify-content:space-between; gap:12px;
  padding:10px 20px; background:var(--sidebar); border-bottom:1px solid var(--border);
  backdrop-filter:blur(6px);
}}
.brand {{ display:flex; align-items:baseline; gap:10px; white-space:nowrap; }}
.brand h1 {{ margin:0; font-size:19px; color:var(--accent); letter-spacing:0.06em; }}
.brand span {{ font-size:12px; color:var(--muted); }}
.tabs {{ display:flex; flex-wrap:wrap; gap:6px; }}
.tab {{
  border:1px solid transparent; background:transparent; color:var(--ink);
  padding:6px 11px; border-radius:999px; font-size:13px; cursor:pointer;
  transition:all .15s;
}}
.tab:hover {{ background:var(--bg-elev); border-color:var(--border); }}
.tab.active {{ background:var(--accent); color:#fff; border-color:var(--accent); }}
.tools {{ display:flex; align-items:center; gap:6px; }}
.icon-btn {{
  border:1px solid var(--border); background:var(--bg-elev); color:var(--ink);
  padding:5px 10px; border-radius:999px; font-size:12px; cursor:pointer;
}}
.container {{ max-width:1180px; margin:0 auto; padding:22px 24px 64px; }}
.panel {{ display:none; }}
.panel.active {{ display:block; animation:fade .16s ease-out; }}
@keyframes fade {{ from {{ opacity:0; transform:translateY(4px); }} to {{ opacity:1; transform:none; }} }}
.hero {{
  background:linear-gradient(135deg,var(--bg-elev),var(--sidebar));
  border:1px solid var(--border); border-left:5px solid var(--accent);
  border-radius:12px; padding:18px 22px; margin-bottom:18px; box-shadow:var(--shadow);
}}
.hero h2 {{ margin:0 0 6px; font-size:22px; color:var(--accent); }}
.hero p {{ margin:0; font-size:14.5px; color:var(--muted); line-height:1.65; }}
.kpi-grid {{ display:grid; grid-template-columns:repeat(auto-fit,minmax(170px,1fr)); gap:12px; margin:16px 0 22px; }}
.kpi {{
  background:var(--bg-elev); border:1px solid var(--border); border-radius:10px;
  padding:14px 16px; box-shadow:var(--shadow);
}}
.kpi .v {{ font-size:25px; font-weight:700; color:var(--accent); }}
.kpi .l {{ font-size:12px; color:var(--muted); margin-top:4px; }}
.card {{
  background:var(--bg-elev); border:1px solid var(--border); border-radius:10px;
  padding:16px 18px; margin-bottom:16px; box-shadow:var(--shadow);
}}
.card h3 {{ margin:0 0 12px; font-size:16px; color:var(--accent); }}
table {{ width:100%; border-collapse:collapse; font-size:13.5px; }}
th, td {{ border-bottom:1px solid var(--border); padding:9px 10px; text-align:left; vertical-align:top; }}
th {{ color:var(--muted); font-weight:600; background:rgba(146,36,36,0.03); }}
tr:last-child td {{ border-bottom:none; }}
code, .mono {{ font-family:ui-monospace,SFMono-Regular,Menlo,Consolas,monospace; font-size:12.5px; }}
.badge {{
  display:inline-block; padding:2px 8px; border-radius:999px; font-size:12px;
  border:1px solid var(--border); background:var(--sidebar); color:var(--ink);
}}
.badge.ok {{ background:var(--ok-soft); color:var(--ok); border-color:var(--ok); }}
.badge.err {{ background:var(--accent-soft); color:var(--accent); border-color:var(--accent); }}
.badge.gold {{ border-color:var(--gold); color:var(--gold); background:rgba(169,124,56,0.1); }}
.ch-link {{
  display:inline-block; font-size:12px; padding:1px 7px; border-radius:6px;
  background:var(--accent-soft); color:var(--accent); border:1px solid transparent;
  cursor:pointer; margin:1px 2px;
}}
.ch-link:hover {{ border-color:var(--accent); text-decoration:none; }}
.grid-2 {{ display:grid; grid-template-columns:repeat(auto-fit,minmax(300px,1fr)); gap:12px; }}
.grid-3 {{ display:grid; grid-template-columns:repeat(auto-fit,minmax(240px,1fr)); gap:12px; }}
.panci-card {{
  border:1px solid var(--border); border-radius:9px; padding:12px 14px;
  background:var(--bg-elev);
}}
.panci-card.fail {{ border-left:4px solid var(--accent); }}
.panci-card.pass {{ border-left:4px solid var(--ok); }}
.panci-head {{ display:flex; justify-content:space-between; align-items:center; gap:8px; margin-bottom:4px; }}
.preset-btn {{
  text-align:left; width:100%; border:1px solid var(--border); border-radius:9px;
  padding:11px 13px; background:var(--bg-elev); color:var(--ink); cursor:pointer;
  transition:all .15s;
}}
.preset-btn:hover, .preset-btn.active {{ border-color:var(--accent); background:var(--accent-soft); }}
.diff-box {{
  border:1px solid var(--border); border-left:4px solid var(--accent);
  background:var(--bg-elev); border-radius:8px; padding:12px 14px; margin-top:12px;
}}
.diff-box.neutral {{ border-left-color:var(--muted); }}
.diff-box.good {{ border-left-color:var(--ok); }}
.controls-row {{ display:flex; flex-wrap:wrap; gap:8px; align-items:center; margin-bottom:14px; }}
.input, .select {{
  border:1px solid var(--border); background:var(--bg-elev); color:var(--ink);
  padding:7px 11px; border-radius:8px; font-size:13.5px;
}}
.input {{ min-width:220px; }}
.person-card {{
  border:1px solid var(--border); border-radius:9px; padding:12px 14px;
  background:var(--bg-elev); cursor:pointer; transition:all .15s;
}}
.person-card:hover, .person-card.active {{ border-color:var(--accent); transform:translateY(-1px); }}
.token-card {{ border:1px solid var(--border); border-radius:10px; padding:14px; background:var(--bg-elev); margin-bottom:12px; }}
.hop-chain {{ display:flex; flex-wrap:wrap; align-items:center; gap:6px; margin-top:10px; }}
.hop {{
  border:1px solid var(--border); background:var(--code); padding:5px 9px;
  border-radius:8px; font-size:12.5px;
}}
.timeline-row {{ display:grid; grid-template-columns:240px 1fr; gap:12px; align-items:center; padding:6px 0; border-bottom:1px dashed var(--border); font-size:13px; }}
.timeline-track {{ position:relative; height:18px; background:var(--code); border-radius:9px; overflow:hidden; }}
.timeline-divider {{ position:absolute; top:0; bottom:0; left:66.666%; width:2px; background:var(--accent); opacity:0.65; }}
.bar {{ position:absolute; top:3px; height:12px; border-radius:6px; }}
.bar.closed {{ background:var(--ok); opacity:0.85; }}
.bar.dangling {{ background:repeating-linear-gradient(90deg,var(--accent) 0 6px,transparent 6px 10px); border:1px solid var(--accent); }}
.reader-layout {{ display:grid; grid-template-columns:290px 1fr; gap:18px; align-items:start; }}
.reader-toc {{
  position:sticky; top:68px; max-height:calc(100vh - 90px); overflow-y:auto;
  background:var(--bg-elev); border:1px solid var(--border); border-radius:10px; padding:10px;
}}
.toc-row {{
  display:block; width:100%; text-align:left; border:none; background:transparent;
  color:var(--ink); padding:5px 8px; border-radius:6px; font-size:12.5px; cursor:pointer;
  white-space:nowrap; overflow:hidden; text-overflow:ellipsis;
}}
.toc-row:hover {{ background:var(--sidebar); }}
.toc-row.active {{ background:var(--accent-soft); color:var(--accent); font-weight:700; }}
.toc-sep {{ font-size:11.5px; color:var(--accent); font-weight:700; padding:8px 8px 4px; border-top:1px dashed var(--border); margin-top:6px; }}
.chapter-card {{
  background:var(--bg-elev); border:1px solid var(--border); border-radius:12px;
  padding:20px 24px; margin-bottom:18px; box-shadow:var(--shadow);
}}
.chapter-card.back40 {{ border-top:3px solid var(--accent); }}
.chapter-card h3 {{ margin:0 0 8px; font-size:20px; color:var(--accent); }}
.prose {{ font-size:16px; line-height:1.95; margin:8px 0 12px; text-indent:2em; }}
.ev-list {{ background:var(--code); border-radius:8px; padding:10px 12px; margin-top:8px; }}
.ev-item {{ display:flex; align-items:flex-start; justify-content:space-between; gap:10px; padding:4px 0; border-bottom:1px dashed var(--border); }}
.ev-item:last-child {{ border-bottom:none; }}
.omit-mini {{
  border:1px solid var(--border); background:var(--bg-elev); color:var(--accent);
  font-size:11.5px; padding:2px 8px; border-radius:6px; cursor:pointer; white-space:nowrap;
}}
.omit-mini:hover {{ background:var(--accent); color:#fff; border-color:var(--accent); }}
.inline-diff {{ font-size:12.5px; padding:6px 10px; margin:4px 0 6px; border-radius:6px; background:var(--accent-soft); color:var(--ink); border-left:3px solid var(--accent); }}
.inline-diff.neutral {{ background:var(--bg-elev); border-left-color:var(--muted); color:var(--muted); }}
.slider-wrap {{ display:flex; align-items:center; gap:12px; flex-wrap:wrap; margin-bottom:14px; }}
input[type=range] {{ flex:1; min-width:220px; accent-color:var(--accent); }}
.meter {{ height:10px; border-radius:6px; background:var(--code); overflow:hidden; margin-top:6px; }}
.meter > span {{ display:block; height:100%; background:var(--accent); transition:width .2s; }}
.static-fallback {{ max-width:960px; margin:20px auto; padding:16px; }}
.js-ready #static-fallback {{ display:none; }}
@media (max-width:900px) {{
  .reader-layout {{ grid-template-columns:1fr; }}
  .reader-toc {{ position:static; max-height:240px; }}
  .timeline-row {{ grid-template-columns:1fr; gap:4px; }}
  .topbar {{ flex-direction:column; align-items:flex-start; }}
}}
</style>
</head>
<body>
<div id="app" hidden>
  <header class="topbar">
    <div class="brand">
      <h1>红楼演算 · Rust</h1>
      <span>120 回纯客观状态机 · 零依赖</span>
    </div>
    <nav class="tabs" id="nav-tabs">
      <button class="tab active" data-tab="audit">📊 审计总览</button>
      <button class="tab" data-tab="trials">🧪 交互试演</button>
      <button class="tab" data-tab="people">👥 人物志</button>
      <button class="tab" data-tab="tokens">💎 信物图鉴</button>
      <button class="tab" data-tab="threads">🧵 因果红线</button>
      <button class="tab" data-tab="snapshots">🧭 天书快照</button>
      <button class="tab" data-tab="reader">📖 百二十回</button>
    </nav>
    <div class="tools">
      <button class="icon-btn" id="theme-btn" title="切换配色">宣纸</button>
    </div>
  </header>

  <main class="container">
    <section class="panel active" id="panel-audit"></section>
    <section class="panel" id="panel-trials"></section>
    <section class="panel" id="panel-people"></section>
    <section class="panel" id="panel-tokens"></section>
    <section class="panel" id="panel-threads"></section>
    <section class="panel" id="panel-snapshots"></section>
    <section class="panel" id="panel-reader"></section>
  </main>
</div>

<div id="static-fallback" class="static-fallback">
  <h1>《红楼梦》Rust 纯客观状态机因果审计与百二十回阅读器</h1>
  <p>共 120 回、{sc_n} 幕、{ev_n} 条客观事件，正文 {char_n} 字符（含标点）。启用 JavaScript 可使用反事实试演、人物志、信物图鉴、因果红线与逐回状态快照。</p>
  <h2>运行期冲突</h2>
  <table><thead><tr><th>回次</th><th>类别</th><th>事件</th><th>判定</th></tr></thead><tbody>{static_conflicts}</tbody></table>
  <h2>全书 120 回正文</h2>
  {static_chapters}
</div>

<script id="hlm-data" type="application/json">{json_payload}</script>
<script>
(function() {{
  "use strict";
  const DATA = JSON.parse(document.getElementById("hlm-data").textContent);
  document.documentElement.classList.add("js-ready");
  document.getElementById("app").hidden = false;

  const esc = (s) => String(s ?? "").replace(/&/g,"&amp;").replace(/</g,"&lt;").replace(/>/g,"&gt;").replace(/"/g,"&quot;").replace(/'/g,"&#39;");
  const byCh = new Map(DATA.chapters.map(c => [c.ch, c]));
  let activeTab = "audit";
  let selectedChapter = 1;
  let showEvents = true;
  let readerFilter = "all";
  let readerQuery = "";
  let selectedPerson = DATA.characters[0] ? DATA.characters[0].name : "";
  let peopleQuery = "";
  let peopleStatus = "all";
  let threadFilter = "all";
  let threadQuery = "";
  let currentOmit = "34.1.2";
  let snapCh = 80;
  let inlineOpen = new Set();

  // Theme switcher
  const themes = [["light","宣纸"],["sepia","古卷"],["dark","夜读"]];
  let themeIdx = 0;
  try {{
    const saved = localStorage.getItem("hlm-theme");
    const found = themes.findIndex(t => t[0] === saved);
    if (found >= 0) themeIdx = found;
  }} catch (_) {{}}
  const applyTheme = () => {{
    const [k, label] = themes[themeIdx];
    document.documentElement.setAttribute("data-theme", k);
    document.getElementById("theme-btn").textContent = label;
    try {{ localStorage.setItem("hlm-theme", k); }} catch (_) {{}}
  }};
  applyTheme();
  document.getElementById("theme-btn").addEventListener("click", () => {{
    themeIdx = (themeIdx + 1) % themes.length;
    applyTheme();
  }});

  function switchTab(tab, opts) {{
    activeTab = tab;
    document.querySelectorAll("#nav-tabs .tab").forEach(b => {{
      b.classList.toggle("active", b.dataset.tab === tab);
    }});
    document.querySelectorAll(".panel").forEach(p => {{
      p.classList.toggle("active", p.id === "panel-" + tab);
    }});
    if (opts && opts.ch) selectedChapter = opts.ch;
    if (opts && opts.omit) currentOmit = opts.omit;
    if (opts && opts.person) selectedPerson = opts.person;
    if (opts && opts.snapCh) snapCh = opts.snapCh;
    renderTab(tab);
    window.scrollTo({{ top: 0, behavior: "instant" }});
  }}

  function jumpChapter(ch) {{
    switchTab("reader", {{ ch }});
    setTimeout(() => {{
      const el = document.getElementById("reader-ch-" + ch);
      if (el) el.scrollIntoView({{ behavior: "smooth", block: "start" }});
    }}, 30);
  }}
  window.__jumpCh = jumpChapter;
  window.__jumpOmit = (key) => switchTab("trials", {{ omit: key }});
  window.__jumpPerson = (name) => switchTab("people", {{ person: name }});

  function chChip(ch) {{
    return `<button class="ch-link" onclick="window.__jumpCh(${{ch}})">第${{ch}}回</button>`;
  }}

  document.querySelectorAll("#nav-tabs .tab").forEach(b => {{
    b.addEventListener("click", () => switchTab(b.dataset.tab));
  }});

  // Keyboard shortcuts
  document.addEventListener("keydown", (e) => {{
    if (e.key === "/" && activeTab === "reader" && document.activeElement.tagName !== "INPUT") {{
      e.preventDefault();
      const el = document.getElementById("reader-search");
      if (el) el.focus();
    }}
  }});

  function renderAudit() {{
    const s = DATA.stats;
    const conflictRows = DATA.conflicts.map(c => `
      <tr>
        <td>${{chChip(c.ch)}}<div class="mono" style="color:var(--muted)">${{c.ch}}.${{c.sc}}.${{c.ev}}</div></td>
        <td><span class="badge err">${{esc(c.cat)}}</span></td>
        <td><code>${{esc(c.src)}}</code></td>
        <td>${{esc(c.reason)}}</td>
      </tr>`).join("");

    const panciCards = DATA.panci.map(p => `
      <div class="panci-card ${{p.ok ? "pass" : "fail"}}">
        <div class="panci-head">
          <strong>${{esc(p.name)}}</strong>
          <span class="badge ${{p.ok ? "ok" : "err"}}">${{p.ok ? "✅ 验谶" : "❌ 违谶"}}</span>
        </div>
        <div style="font-size:12px;color:var(--muted);margin-bottom:4px;">设谶于 ${{chChip(p.ch)}} · “${{esc(p.contract)}}”</div>
        <div style="font-size:13px;">${{esc(p.msg)}}</div>
      </div>`).join("");

    const danglingRows = DATA.dangling.map(d => `
      <tr>
        <td>${{chChip(d.start)}}</td>
        <td><strong>${{esc(d.name)}}</strong></td>
        <td>推进 ${{d.pushes}} 次，至第 120 回仍未销账</td>
      </tr>`).join("");

    const closedRows = DATA.closed.map(r => `
      <tr>
        <td>${{chChip(r.start)}} → ${{chChip(r.end)}}</td>
        <td><strong>${{esc(r.name)}}</strong></td>
        <td>${{esc(r.closing)}}</td>
      </tr>`).join("");

    document.getElementById("panel-audit").innerHTML = `
      <div class="hero">
        <h2>纯客观状态机 · 因果与判词自动审计</h2>
        <p>全书 120 回绝不在后 40 回预先贴“冲突”标签。所有时间线硬伤、立场反转、断头悬案与第五回判词违背，均由 Rust 状态机重放 ${{s.events}} 条客观事件自动推算得出。</p>
      </div>
      <div class="kpi-grid">
        <div class="kpi"><div class="v">${{s.chapters}} 回</div><div class="l">${{s.scenes}} 幕 · ${{s.events}} 条事件</div></div>
        <div class="kpi"><div class="v">${{s.chars.toLocaleString()}}</div><div class="l">正文字数（含标点）</div></div>
        <div class="kpi"><div class="v">${{s.conflicts}} 处</div><div class="l">运行期自动冲突（前80回 0 处）</div></div>
        <div class="kpi"><div class="v">${{s.panciOk}} / ${{s.panciFail}}</div><div class="l">判词验谶 / 违谶</div></div>
        <div class="kpi"><div class="v">${{s.closed}} / ${{s.dangling}}</div><div class="l">闭环因果 / 断头悬案</div></div>
        <div class="kpi"><div class="v">${{s.characters}} 位</div><div class="l">建档人物 · ${{s.tokens}} 件信物</div></div>
      </div>
      <div class="card">
        <h3>一、运行期自动捕获的客观冲突（共 ${{DATA.conflicts.length}} 处，全部出现于后 40 回）</h3>
        <table><thead><tr><th>定位</th><th>类别</th><th>触发事件</th><th>状态机判定</th></tr></thead><tbody>${{conflictRows}}</tbody></table>
      </div>
      <div class="card">
        <h3>二、第五回判词契约 · 合卷机器自动核验（${{s.panciOk}} 验谶 / ${{s.panciFail}} 违谶）</h3>
        <div class="grid-2">${{panciCards}}</div>
      </div>
      <div class="card">
        <h3>三、断头悬案（前 80 回埋设，第 120 回合卷未销账，共 ${{DATA.dangling.length}} 条）</h3>
        <table><thead><tr><th>起因回</th><th>因果名称</th><th>状态</th></tr></thead><tbody>${{danglingRows}}</tbody></table>
      </div>
      <div class="card">
        <h3>四、已闭环因果（共 ${{DATA.closed.length}} 条）</h3>
        <table><thead><tr><th>起止回</th><th>因果名称</th><th>结语</th></tr></thead><tbody>${{closedRows}}</tbody></table>
      </div>`;
  }}

  function renderDiffHtml(key) {{
    const d = DATA.trials[key];
    const [ch, sc, ev] = key.split(".");
    const chObj = byCh.get(Number(ch));
    const evObj = chObj && chObj.scenes[Number(sc)-1] && chObj.scenes[Number(sc)-1].events[Number(ev)-1];
    const src = evObj ? evObj.src : "";
    if (!d) return `<div class="diff-box neutral">未找到指令 ${{esc(key)}}</div>`;
    const cls = !d.c ? "neutral" : (d.add && d.add.length ? "" : "good");
    let detail = "";
    if (d.add && d.add.length) {{
      detail += `<div style="margin-top:8px;"><strong>+ 新增冲突（${{d.add.length}}）：</strong>` +
        d.add.map(x => `<div style="margin:4px 0;">${{chChip(x.ch)}} <span class="badge err">${{esc(x.cat)}}</span> <code>${{esc(x.src)}}</code> — ${{esc(x.r)}}</div>`).join("") + `</div>`;
    }}
    if (d.rem && d.rem.length) {{
      detail += `<div style="margin-top:8px;"><strong>- 消除基准冲突（${{d.rem.length}}）：</strong>` +
        d.rem.map(x => `<div style="margin:4px 0;">${{chChip(x.ch)}} <span class="badge ok">${{esc(x.cat)}}</span> <code>${{esc(x.src)}}</code></div>`).join("") + `</div>`;
    }}
    if (d.pc && d.pc.length) {{
      detail += `<div style="margin-top:8px;"><strong>判词核验变动（${{d.pc.length}}）：</strong>` +
        d.pc.map(x => `<div style="margin:4px 0;"><strong>${{esc(x.p)}}</strong>：${{x.b ? "验" : "违"}} → <span class="badge ${{x.t ? "ok" : "err"}}">${{x.t ? "验" : "违"}}</span> — ${{esc(x.m)}}</div>`).join("") + `</div>`;
    }}
    if (d.da && d.da.length) {{
      detail += `<div style="margin-top:8px;"><strong>+ 新增断头因果：</strong>${{d.da.map(n => `<span class="badge err">${{esc(n)}}</span>`).join(" ")}}</div>`;
    }}
    if (d.dr && d.dr.length) {{
      detail += `<div style="margin-top:8px;"><strong>- 消除断头因果：</strong>${{d.dr.map(n => `<span class="badge ok">${{esc(n)}}</span>`).join(" ")}}</div>`;
    }}
    return `
      <div class="diff-box ${{cls}}">
        <div style="display:flex;justify-content:space-between;align-items:center;gap:8px;flex-wrap:wrap;">
          <div><strong>试演定位：</strong>${{chChip(Number(ch))}} <span class="mono">${{esc(key)}}</span></div>
          <span class="badge ${{d.c ? "err" : "ok"}}">${{d.c ? "影响后文契约" : "无新增客观冲突"}}</span>
        </div>
        <div style="margin:8px 0;">被跳过事件：<code>${{esc(src)}}</code></div>
        <div style="font-size:14px;"><strong>Rust 审计结论：</strong>${{esc(d.s)}}</div>
        <div style="font-size:12px;color:var(--muted);margin-top:6px;">终局黛玉泪债余额：${{d.t}}</div>
        ${{detail}}
      </div>`;
  }}

  function renderTrials() {{
    const presetHtml = DATA.presets.map(p => `
      <button class="preset-btn ${{currentOmit === p.key ? "active" : ""}}" data-omit="${{esc(p.key)}}">
        <div style="font-size:12px;color:var(--muted);" class="mono">${{esc(p.key)}}</div>
        <div style="font-size:13.5px;margin-top:2px;">${{esc(p.label)}}</div>
      </button>`).join("");

    const allEvents = [];
    DATA.chapters.forEach(c => c.scenes.forEach((sc, si) => sc.events.forEach(ev => {{
      const tr = DATA.trials[ev.key];
      const mark = tr && tr.c ? "⚡ " : "";
      allEvents.push(`<option value="${{esc(ev.key)}}" ${{currentOmit === ev.key ? "selected" : ""}}>${{mark}}第${{c.ch}}回 (${{ev.key}}) ${{esc(ev.src.slice(0, 42))}}</option>`);
    }})));

    document.getElementById("panel-trials").innerHTML = `
      <div class="hero">
        <h2>反事实试演（Omit Lab）</h2>
        <p>全书每一条 Rust 事件的删除试演结果均已由 Rust 状态机在构建期预先算出。点击预设或下拉任选一条指令（标 ⚡ 者会改变冲突、判词或因果终态），即时查看后文如何穿帮或消解矛盾。</p>
      </div>
      <div class="card">
        <h3>经典预设试演</h3>
        <div class="grid-2">${{presetHtml}}</div>
      </div>
      <div class="card">
        <h3>自选任意指令试删（覆盖全书 ${{DATA.stats.events}} 条客观事件）</h3>
        <div class="controls-row">
          <select id="omit-select" class="select" style="flex:1;max-width:720px;">${{allEvents.join("")}}</select>
          <button class="icon-btn" id="jump-omit-ch">跳到该回阅读</button>
        </div>
        <div id="omit-result">${{renderDiffHtml(currentOmit)}}</div>
      </div>`;

    document.querySelectorAll(".preset-btn").forEach(b => {{
      b.addEventListener("click", () => {{
        currentOmit = b.dataset.omit;
        renderTrials();
      }});
    }});
    document.getElementById("omit-select").addEventListener("change", (e) => {{
      currentOmit = e.target.value;
      document.getElementById("omit-result").innerHTML = renderDiffHtml(currentOmit);
      document.querySelectorAll(".preset-btn").forEach(b => b.classList.toggle("active", b.dataset.omit === currentOmit));
    }});
    document.getElementById("jump-omit-ch").addEventListener("click", () => {{
      jumpChapter(Number(currentOmit.split(".")[0]));
    }});
  }}

  function renderPeople() {{
    const statuses = ["all", ...new Set(DATA.characters.map(p => p.status))];
    const filtered = DATA.characters.filter(p =>
      (peopleStatus === "all" || p.status === peopleStatus) &&
      (!peopleQuery || p.name.includes(peopleQuery))
    );
    const cur = DATA.characters.find(p => p.name === selectedPerson) || filtered[0] || DATA.characters[0];

    const cards = filtered.map(p => `
      <div class="person-card ${{cur && cur.name === p.name ? "active" : ""}}" data-person="${{esc(p.name)}}">
        <div style="display:flex;justify-content:space-between;align-items:center;">
          <strong>${{esc(p.name)}}</strong>
          <span class="badge ${{p.status === "离世" || p.status === "失踪" ? "err" : p.status === "出家" ? "gold" : "ok"}}">${{esc(p.status)}}</span>
        </div>
        <div style="font-size:12px;color:var(--muted);margin-top:4px;">居所：${{esc(p.place || "未记")}} · ${{p.chapters.length}} 回 / ${{p.events}} 事件</div>
      </div>`).join("");

    const detail = cur ? `
      <div class="card" style="position:sticky;top:68px;">
        <div style="display:flex;justify-content:space-between;align-items:center;gap:8px;flex-wrap:wrap;">
          <h3 style="margin:0;font-size:20px;">${{esc(cur.name)}}</h3>
          <span class="badge ${{cur.status === "离世" || cur.status === "失踪" ? "err" : "ok"}}">${{esc(cur.status)}}</span>
        </div>
        <p style="font-size:13.5px;color:var(--muted);margin:8px 0;">终局居所：<strong>${{esc(cur.place || "未记录")}}</strong>${{cur.death ? ` · 离世：${{chChip(cur.death.ch)}}（${{esc(cur.death.cause)}}）` : ""}}</p>
        <div style="margin:10px 0;"><strong>终局持有信物：</strong>${{cur.tokens.length ? cur.tokens.map(t => `<span class="badge gold">${{esc(t)}}</span>`).join(" ") : "无"}}</div>
        ${{cur.vows.length ? `<div style="margin:10px 0;"><strong>立誓：</strong>` + cur.vows.map(v => `<div style="font-size:13px;margin:3px 0;">${{chChip(v.ch)}} [${{esc(v.k)}}] ${{esc(v.v)}}</div>`).join("") + `</div>` : ""}}
        ${{cur.deeds.length ? `<div style="margin:10px 0;"><strong>践行：</strong>` + cur.deeds.map(v => `<div style="font-size:13px;margin:3px 0;">${{chChip(v.ch)}} [${{esc(v.k)}}] ${{esc(v.v)}}</div>`).join("") + `</div>` : ""}}
        <div style="margin:10px 0;"><strong>出场回次（${{cur.chapters.length}} 回）：</strong><div>${{cur.chapters.map(chChip).join("") || "无"}}</div></div>
        ${{cur.transfers.length ? `<div style="margin:10px 0;"><strong>信物流转记录：</strong>` + cur.transfers.map(t => `<div style="font-size:13px;margin:3px 0;">${{chChip(t.ch)}} <strong>${{esc(t.item)}}</strong> — ${{esc(t.desc)}}</div>`).join("") + `</div>` : ""}}
      </div>` : "";

    document.getElementById("panel-people").innerHTML = `
      <div class="hero">
        <h2>人物志（${{DATA.characters.length}} 位建档人物）</h2>
        <p>由事件账本自动聚合每人终局身份、居所、立誓与践行对照、持有信物及全部出场回次。点击回次可直接跳入阅读。</p>
      </div>
      <div class="controls-row">
        <input class="input" id="people-q" placeholder="搜索人物名…" value="${{esc(peopleQuery)}}">
        <select class="select" id="people-st">${{statuses.map(st => `<option value="${{esc(st)}}" ${{peopleStatus === st ? "selected" : ""}}>${{st === "all" ? "全部终态" : esc(st)}}</option>`).join("")}}</select>
      </div>
      <div class="grid-2" style="align-items:start;">
        <div class="grid-3">${{cards || "<p>未匹配到人物</p>"}}</div>
        <div>${{detail}}</div>
      </div>`;

    document.getElementById("people-q").addEventListener("input", (e) => {{ peopleQuery = e.target.value.trim(); renderPeople(); }});
    document.getElementById("people-st").addEventListener("change", (e) => {{ peopleStatus = e.target.value; renderPeople(); }});
    document.querySelectorAll(".person-card").forEach(el => {{
      el.addEventListener("click", () => {{ selectedPerson = el.dataset.person; renderPeople(); }});
    }});
  }}

  function renderTokens() {{
    const html = DATA.tokens.map(t => `
      <div class="token-card">
        <div style="display:flex;justify-content:space-between;align-items:center;gap:8px;">
          <strong style="font-size:16px;color:var(--accent);">💎 ${{esc(t.name)}}</strong>
          <span class="badge ${{t.state.includes("焚毁") || t.state.includes("失落") ? "err" : "ok"}}">终态：${{esc(t.state)}}</span>
        </div>
        <div class="hop-chain">
          ${{t.hops.map((h, i) => `${{i > 0 ? "<span style='color:var(--muted)'>→</span>" : ""}}<div class="hop">${{chChip(h.ch)}} ${{esc(h.desc)}}</div>`).join("") || "<span style='color:var(--muted);font-size:13px;'>暂无流转记录</span>"}}
        </div>
      </div>`).join("");

    document.getElementById("panel-tokens").innerHTML = `
      <div class="hero">
        <h2>信物图鉴（${{DATA.tokens.length}} 件核心信物）</h2>
        <p>每件信物的首次登记、移交、遗失、寻回与焚毁均受 Rust 所有权状态机严格核查。点击节点回次即可直达原文。</p>
      </div>
      ${{html}}`;
  }}

  function renderThreads() {{
    const all = [
      ...DATA.dangling.map(d => ({{ name: d.name, start: d.start, end: 120, pushes: d.pushes, closed: false, closing: "合卷未销账" }})),
      ...DATA.closed.map(r => ({{ name: r.name, start: r.start, end: r.end, pushes: r.pushes, closed: true, closing: r.closing }})),
    ].sort((a, b) => a.start - b.start);

    const filtered = all.filter(t =>
      (threadFilter === "all" || (threadFilter === "dangling" ? !t.closed : t.closed)) &&
      (!threadQuery || t.name.includes(threadQuery) || t.closing.includes(threadQuery))
    );

    const rows = filtered.map(t => {{
      const left = ((t.start - 1) / 119 * 100).toFixed(2);
      const width = Math.max(1.5, ((t.end - t.start) / 119 * 100)).toFixed(2);
      return `
        <div class="timeline-row">
          <div>
            <div style="font-weight:600;">${{esc(t.name)}}</div>
            <div style="font-size:11.5px;color:var(--muted);">${{chChip(t.start)}} → ${{t.closed ? chChip(t.end) : "<span class='badge err'>未了</span>"}} · 推进${{t.pushes}}次</div>
          </div>
          <div>
            <div class="timeline-track" title="${{esc(t.closing)}}">
              <div class="timeline-divider" title="第80回分界线"></div>
              <div class="bar ${{t.closed ? "closed" : "dangling"}}" style="left:${{left}}%;width:${{width}}%;"></div>
            </div>
          </div>
        </div>`;
    }}).join("");

    document.getElementById("panel-threads").innerHTML = `
      <div class="hero">
        <h2>因果红线图谱（${{DATA.stats.closed}} 闭环 / ${{DATA.stats.dangling}} 断头）</h2>
        <p>实线绿条为前后呼应并成功销账的因果弧；红虚线为前 80 回埋设却至第 120 回未销账的断头悬案。竖红线标示第 80 / 81 回分界。</p>
      </div>
      <div class="controls-row">
        <button class="tab ${{threadFilter === "all" ? "active" : ""}}" data-tf="all">全部 (${{all.length}})</button>
        <button class="tab ${{threadFilter === "dangling" ? "active" : ""}}" data-tf="dangling">断头悬案 (${{DATA.dangling.length}})</button>
        <button class="tab ${{threadFilter === "closed" ? "active" : ""}}" data-tf="closed">已闭环 (${{DATA.closed.length}})</button>
        <input class="input" id="thread-q" placeholder="过滤因果名称…" value="${{esc(threadQuery)}}">
      </div>
      <div class="card">
        <div style="display:flex;justify-content:space-between;font-size:11.5px;color:var(--muted);padding-left:252px;margin-bottom:4px;">
          <span>第1回</span><span>第40回</span><span style="color:var(--accent);font-weight:700;">第80回分界</span><span>第120回</span>
        </div>
        ${{rows || "<p>未匹配到因果线索</p>"}}
      </div>`;

    document.querySelectorAll("[data-tf]").forEach(b => b.addEventListener("click", () => {{ threadFilter = b.dataset.tf; renderThreads(); }}));
    document.getElementById("thread-q").addEventListener("input", (e) => {{ threadQuery = e.target.value.trim(); renderThreads(); }});
  }}

  function renderSnapshots() {{
    const snap = DATA.snapshots[snapCh - 1] || DATA.snapshots[0];
    const chObj = byCh.get(snap.ch);
    const keyMarks = [1, 5, 34, 62, 80, 94, 97, 98, 105, 119, 120];
    const statusPills = Object.entries(snap.counts).map(([k, v]) => `<span class="badge ${{k === "离世" || k === "失踪" ? "err" : k === "出家" ? "gold" : ""}}">${{esc(k)}}：${{v}}</span>`).join(" ");
    const tokenRows = Object.entries(snap.tokens).map(([k, v]) => `<tr><td><strong>${{esc(k)}}</strong></td><td>${{esc(v)}}</td></tr>`).join("");
    const paidPct = ((4 - snap.tear) / 4 * 100);

    document.getElementById("panel-snapshots").innerHTML = `
      <div class="hero">
        <h2>天书 · 逐回世界状态快照（第 1–120 回）</h2>
        <p>拖动滑块检视每一回末的贾府世运、黛玉还泪余额、人物状态分布、信物实时归属与悬而未决的因果清单。</p>
      </div>
      <div class="card">
        <div class="slider-wrap">
          <button class="icon-btn" id="snap-prev">← 上一回</button>
          <input type="range" id="snap-range" min="1" max="120" value="${{snapCh}}">
          <button class="icon-btn" id="snap-next">下一回 →</button>
          <strong style="font-size:17px;color:var(--accent);">第 ${{snap.ch}} 回末</strong>
        </div>
        <div class="controls-row">
          ${{keyMarks.map(m => `<button class="ch-link" onclick="window.__setSnap(${{m}})">第${{m}}回</button>`).join("")}}
        </div>
        <div style="font-size:13.5px;color:var(--muted);margin-bottom:14px;">${{esc(chObj ? chObj.title : "")}} · ${{chChip(snap.ch)}}</div>
        <div class="kpi-grid">
          <div class="kpi"><div class="v" style="font-size:19px;">${{esc(snap.era)}}</div><div class="l">贾府世运态</div></div>
          <div class="kpi"><div class="v">${{snap.tear}} / 4</div><div class="l">黛玉泪债余额</div><div class="meter"><span style="width:${{paidPct}}%"></span></div></div>
          <div class="kpi"><div class="v">${{Object.keys(snap.tokens).length}} / ${{DATA.stats.tokens}}</div><div class="l">已入册信物</div></div>
          <div class="kpi"><div class="v">${{snap.pending.length}}</div><div class="l">未了因果数</div></div>
        </div>
        <div style="margin-bottom:14px;"><strong>已入局人物状态分布：</strong><div style="margin-top:6px;display:flex;flex-wrap:wrap;gap:6px;">${{statusPills}}</div></div>
        <div class="grid-2">
          <div>
            <h3>实时信物账</h3>
            <table><thead><tr><th>信物</th><th>当前状态</th></tr></thead><tbody>${{tokenRows || "<tr><td colspan='2'>尚未有信物登记</td></tr>"}}</tbody></table>
          </div>
          <div>
            <h3>此刻未了因果（${{snap.pending.length}} 条）</h3>
            <div style="display:flex;flex-wrap:wrap;gap:6px;">${{snap.pending.map(n => `<span class="badge">${{esc(n)}}</span>`).join("") || "<span class='badge ok'>全部已结</span>"}}</div>
          </div>
        </div>
      </div>`;

    window.__setSnap = (m) => {{ snapCh = Math.max(1, Math.min(120, m)); renderSnapshots(); }};
    document.getElementById("snap-range").addEventListener("input", (e) => {{ snapCh = Number(e.target.value); renderSnapshots(); }});
    document.getElementById("snap-prev").addEventListener("click", () => window.__setSnap(snapCh - 1));
    document.getElementById("snap-next").addEventListener("click", () => window.__setSnap(snapCh + 1));
  }}

  function renderReader() {{
    const q = readerQuery.trim();
    const list = DATA.chapters.filter(c => {{
      if (readerFilter === "front80" && c.ch > 80) return false;
      if (readerFilter === "back40" && c.ch <= 80) return false;
      if (!q) return true;
      return c.title.includes(q) || c.scenes.some(sc =>
        sc.title.includes(q) || sc.prose.includes(q) || sc.events.some(ev => ev.src.includes(q))
      );
    }});

    let tocHtml = "";
    let seenBack = false;
    list.forEach(c => {{
      if (c.ch >= 81 && !seenBack && readerFilter === "all") {{
        tocHtml += `<div class="toc-sep">── 后四十回（程高续书）──</div>`;
        seenBack = true;
      }}
      tocHtml += `<button class="toc-row ${{selectedChapter === c.ch ? "active" : ""}}" onclick="window.__jumpCh(${{c.ch}})">第${{String(c.ch).padStart(3,"0")}}回 ${{esc(c.title)}}</button>`;
    }});

    const cards = list.map(c => {{
      const divider = c.ch === 81 && readerFilter === "all"
        ? `<div class="hero" style="border-left-color:var(--accent);background:var(--accent-soft);"><h2>状态机分界线：第 80 回末 / 第 81 回初</h2><p>以下进入程高本后四十回。程序继续按同一套 Rust 状态机重放，不加任何特殊开关。</p></div>`
        : "";
      const scenesHtml = c.scenes.map((sc, si) => {{
        const evHtml = showEvents ? `<div class="ev-list">` + sc.events.map(ev => {{
          const tr = DATA.trials[ev.key];
          const isOpen = inlineOpen.has(ev.key);
          const impactTag = tr && tr.c ? "⚡ " : "";
          const diff = isOpen && tr ? `<div class="inline-diff ${{tr.c ? "" : "neutral"}}">${{esc(tr.s)}} <button class="omit-mini" onclick="window.__jumpOmit('${{ev.key}}')">完整试演 →</button></div>` : "";
          return `<div><div class="ev-item"><code class="mono">${{ev.i}}. ${{esc(ev.src)}}</code><button class="omit-mini" data-inline="${{ev.key}}">${{impactTag}}${{isOpen ? "收起" : "试删"}}</button></div>${{diff}}</div>`;
        }}).join("") + `</div>` : "";
        return `<div style="margin-top:10px;"><h4 style="margin:6px 0;color:var(--muted);">第${{si+1}}幕 · ${{esc(sc.title)}}</h4><p class="prose">${{esc(sc.prose)}}</p>${{evHtml}}</div>`;
      }}).join("");
      return `${{divider}}<article class="chapter-card ${{c.ch > 80 ? "back40" : ""}}" id="reader-ch-${{c.ch}}">
        <div style="display:flex;justify-content:space-between;align-items:center;gap:8px;flex-wrap:wrap;">
          <h3>第${{c.ch}}回　${{esc(c.title)}}</h3>
          <span class="badge ${{c.ch > 80 ? "err" : ""}}">${{esc(c.part)}}</span>
        </div>
        ${{scenesHtml}}
      </article>`;
    }}).join("");

    document.getElementById("panel-reader").innerHTML = `
      <div class="controls-row">
        <input class="input" id="reader-search" placeholder="搜索回目、正文或 Rust 事件（按 / 聚焦）…" value="${{esc(readerQuery)}}">
        <button class="tab ${{readerFilter === "all" ? "active" : ""}}" data-rf="all">全书 120 回</button>
        <button class="tab ${{readerFilter === "front80" ? "active" : ""}}" data-rf="front80">前八十回</button>
        <button class="tab ${{readerFilter === "back40" ? "active" : ""}}" data-rf="back40">后四十回</button>
        <button class="icon-btn" id="toggle-ev">${{showEvents ? "隐藏 Rust 事件" : "显示 Rust 事件"}}</button>
        <span style="font-size:12.5px;color:var(--muted);">显示 ${{list.length}} 回</span>
      </div>
      <div class="reader-layout">
        <aside class="reader-toc">${{tocHtml || "<div style='padding:8px;color:var(--muted);'>无匹配回次</div>"}}</aside>
        <div>${{cards || "<div class='card'>未检索到匹配章节。</div>"}}</div>
      </div>`;

    document.getElementById("reader-search").addEventListener("input", (e) => {{
      readerQuery = e.target.value;
      const pos = e.target.selectionStart;
      renderReader();
      const inp = document.getElementById("reader-search");
      if (inp) {{ inp.focus(); inp.setSelectionRange(pos, pos); }}
    }});
    document.querySelectorAll("[data-rf]").forEach(b => b.addEventListener("click", () => {{ readerFilter = b.dataset.rf; renderReader(); }}));
    document.getElementById("toggle-ev").addEventListener("click", () => {{ showEvents = !showEvents; renderReader(); }});
    document.querySelectorAll("[data-inline]").forEach(b => b.addEventListener("click", () => {{
      const k = b.dataset.inline;
      if (inlineOpen.has(k)) inlineOpen.delete(k); else inlineOpen.add(k);
      renderReader();
    }}));
  }}

  function renderTab(tab) {{
    if (tab === "audit") renderAudit();
    else if (tab === "trials") renderTrials();
    else if (tab === "people") renderPeople();
    else if (tab === "tokens") renderTokens();
    else if (tab === "threads") renderThreads();
    else if (tab === "snapshots") renderSnapshots();
    else if (tab === "reader") renderReader();
  }}

  // Deep link support (#c97 or #tab=trials&omit=34.1.2)
  const h = (location.hash || "").slice(1);
  if (/^c\d+$/.test(h)) {{
    jumpChapter(Number(h.slice(1)));
  }} else if (h.includes("=")) {{
    const sp = new URLSearchParams(h);
    const tab = sp.get("tab") || "audit";
    switchTab(tab, {{
      ch: sp.get("ch") ? Number(sp.get("ch")) : undefined,
      omit: sp.get("omit") || undefined,
      person: sp.get("p") || undefined,
      snapCh: sp.get("ch") ? Number(sp.get("ch")) : undefined,
    }});
  }} else {{
    renderAudit();
  }}
}})();
</script>
</body>
</html>
"##,
        sc_n = sc_n,
        ev_n = ev_n,
        char_n = char_n,
        static_conflicts = static_conflicts,
        static_chapters = static_chapters,
        json_payload = json,
    )
}
