//! 零外部依赖离线 HTML 阅读与试演器生成器（`cargo run -- html > hongloumeng.html`）

use crate::audit::{运行审计, 审计模式};
use crate::state::回目;

fn esc(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

pub fn 生成离线阅读器(volumes: &[&[回目]]) -> String {
    let report = 运行审计(volumes, 审计模式::CollectChengGao, None);

    // 预设 4 个经典反事实试演，直接由 Rust 状态机实时算出来嵌进 HTML
    let trials = [
        ("删去第34回宝玉赠旧帕（34.1.2）", (34u32, 1usize, 2usize)),
        ("删去第3回黛玉初见落泪（3.1.5）", (3u32, 1usize, 5usize)),
        ("删去第94回宝玉遗失通灵玉（94.1.2）", (94u32, 1usize, 2usize)),
        ("删去第66回柳湘莲赠鸳鸯剑（66.1.2）", (66u32, 1usize, 2usize)),
    ];

    let mut trial_html = String::new();
    for (label, omit) in trials {
        let r = 运行审计(volumes, 审计模式::CollectChengGao, Some(omit));
        // Find the newly introduced conflict compared to baseline
        let baseline_len = report.运行期冲突.len();
        let mut msg = String::from("运行期未触发新冲突");
        for c in &r.运行期冲突 {
            if !report.运行期冲突.iter().any(|b| b.回次 == c.回次 && b.源码 == c.源码) {
                msg = format!("第{}回·第{}幕·指令#{} [{}]：{}", c.回次, c.幕号, c.指令号, c.类别, c.原因);
                break;
            }
        }
        if msg == "运行期未触发新冲突" && r.运行期冲突.len() != baseline_len {
            if let Some(last) = r.运行期冲突.last() {
                msg = format!("{}", last);
            }
        }
        trial_html.push_str(&format!(
            "<div class='trial-card'><strong>{}</strong><div class='trial-res'>{}</div></div>\n",
            esc(label),
            esc(&msg)
        ));
    }

    let mut toc_html = String::new();
    let mut chapters_html = String::new();
    for vol in volumes {
        for ch in *vol {
            if ch.回次 == 81 {
                toc_html.push_str("<div class='toc-divider'>── 以下为后四十回 ──</div>\n");
                chapters_html.push_str("<div class='boundary-banner'>⚠️ 状态机分界线：第 80 回末 / 第 81 回初（以下进入程高本后四十回）</div>\n");
            }
            toc_html.push_str(&format!(
                "<a class='toc-item' href='#c{}'>第{:03}回 {}</a>\n",
                ch.回次, ch.回次, esc(ch.标题)
            ));
            chapters_html.push_str(&format!(
                "<section class='chapter' id='c{}'><h2>第{}回　{}</h2>",
                ch.回次, ch.回次, esc(ch.标题)
            ));
            for (si, scene) in ch.幕列.iter().enumerate() {
                chapters_html.push_str(&format!(
                    "<div class='scene'><h3>第{}幕 · {}</h3><p class='prose'>{}</p><pre class='events'>",
                    si + 1, esc(scene.标题), esc(scene.正文)
                ));
                for (ei, src) in scene.源码列.iter().enumerate() {
                    chapters_html.push_str(&format!("{}. {}\n", ei + 1, esc(src)));
                }
                chapters_html.push_str("</pre></div>");
            }
            chapters_html.push_str("</section>\n");
        }
    }

    let closed = report.终态.已结因果列表();
    let dangling = report.终态.未了因果列表();
    let panci_ok = report.判词核验.iter().filter(|p| p.通过).count();
    let panci_fail = report.判词核验.len() - panci_ok;

    let mut conflict_rows = String::new();
    for c in &report.运行期冲突 {
        conflict_rows.push_str(&format!(
            "<tr><td>第{}回</td><td>{}</td><td><code>{}</code></td><td>{}</td></tr>\n",
            c.回次, esc(c.类别), esc(&c.源码), esc(&c.原因)
        ));
    }

    let mut panci_rows = String::new();
    for p in &report.判词核验 {
        let badge = if p.通过 { "<span class='ok'>✅ 验谶</span>" } else { "<span class='err'>❌ 违谶</span>" };
        panci_rows.push_str(&format!(
            "<tr><td>{}</td><td>{}</td><td>{}</td></tr>\n",
            esc(&format!("{:?}", p.判词)), badge, esc(&p.机器判定说明)
        ));
    }

    let mut dangling_rows = String::new();
    for d in &dangling {
        dangling_rows.push_str(&format!(
            "<tr><td>第{}回</td><td>{}</td><td>推进 {} 次，至第 120 回未销账</td></tr>\n",
            d.起因回, esc(d.名称), d.推进次数
        ));
    }

    format!(
        r##"<!DOCTYPE html>
<html lang="zh-CN">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1">
<title>红楼梦 · Rust 百二十回可执行章回与因果审计</title>
<style>
:root {{ --bg:#faf7f2; --card:#ffffff; --ink:#241e1a; --muted:#6f645c; --accent:#9b2c2c; --border:#e6dfd5; --code:#f4efe6; }}
body {{ margin:0; font-family:-apple-system,BlinkMacSystemFont,"PingFang SC","Songti SC",serif; background:var(--bg); color:var(--ink); display:flex; min-height:100vh; }}
nav {{ width:280px; position:sticky; top:0; height:100vh; overflow-y:auto; border-right:1px solid var(--border); background:#f4efe7; padding:16px; box-sizing:border-box; flex-shrink:0; }}
nav h1 {{ font-size:18px; margin:0 0 8px; color:var(--accent); }}
.toc-item {{ display:block; font-size:12.5px; color:var(--ink); text-decoration:none; padding:4px 6px; border-radius:4px; white-space:nowrap; overflow:hidden; text-overflow:ellipsis; }}
.toc-item:hover {{ background:#e9e1d4; }}
.toc-divider {{ margin:10px 0; font-size:12px; color:var(--accent); font-weight:bold; text-align:center; }}
main {{ flex:1; max-width:960px; margin:0 auto; padding:28px 36px; }}
.kpi-grid {{ display:grid; grid-template-columns:repeat(4,1fr); gap:12px; margin:16px 0 24px; }}
.kpi {{ background:var(--card); border:1px solid var(--border); border-radius:8px; padding:14px; }}
.kpi .v {{ font-size:24px; font-weight:700; color:var(--accent); }}
.kpi .l {{ font-size:12px; color:var(--muted); margin-top:4px; }}
table {{ width:100%; border-collapse:collapse; background:var(--card); margin:12px 0 24px; font-size:13.5px; }}
th,td {{ border:1px solid var(--border); padding:8px 10px; text-align:left; vertical-align:top; }}
th {{ background:#f4efe7; }}
.ok {{ color:#276749; font-weight:bold; }}
.err {{ color:#9b2c2c; font-weight:bold; }}
.trial-card {{ background:var(--card); border-left:4px solid var(--accent); padding:10px 14px; margin:10px 0; border-radius:4px; }}
.trial-res {{ font-size:13px; color:var(--muted); margin-top:4px; }}
.chapter {{ background:var(--card); border:1px solid var(--border); border-radius:8px; padding:18px 22px; margin:18px 0; }}
.chapter h2 {{ margin:0 0 12px; font-size:19px; color:var(--accent); border-bottom:1px solid var(--border); padding-bottom:8px; }}
.scene h3 {{ font-size:14.5px; margin:12px 0 6px; color:#4a3f35; }}
.prose {{ line-height:1.8; margin:6px 0 10px; font-size:15px; }}
.events {{ background:var(--code); padding:10px 12px; border-radius:6px; font-size:12.5px; overflow-x:auto; font-family:ui-monospace,SFMono-Regular,Menlo,monospace; margin:0; }}
.boundary-banner {{ background:#fff5f5; border:1px solid #feb2b2; color:#9b2c2c; padding:12px 16px; border-radius:8px; font-weight:bold; margin:24px 0; }}
@media (max-width:860px) {{ nav {{ display:none; }} .kpi-grid {{ grid-template-columns:repeat(2,1fr); }} main {{ padding:16px; }} }}
</style>
</head>
<body>
<nav>
  <h1>红楼梦 · Rust</h1>
  <div style="font-size:12px;color:#6f645c;margin-bottom:12px;">120 回可执行章回 · 零依赖</div>
  <a class="toc-item" href="#audit">📊 编译器因果审计总览</a>
  <a class="toc-item" href="#trials">🧪 反事实试演（Omit）</a>
  <div class="toc-divider">── 全书 120 回目录 ──</div>
  {toc}
</nav>
<main>
  <section id="audit">
    <h1>《红楼梦》Rust 纯客观状态机因果审计</h1>
    <div class="kpi-grid">
      <div class="kpi"><div class="v">120 回</div><div class="l">执行 {cmds} 条客观事件</div></div>
      <div class="kpi"><div class="v">{closed_n} 条</div><div class="l">已闭环因果</div></div>
      <div class="kpi"><div class="v">{dangling_n} 条</div><div class="l">断头悬案（未销账）</div></div>
      <div class="kpi"><div class="v">{conf_n} / {pf_n}</div><div class="l">运行期冲突 / 判词违背</div></div>
    </div>
    <h3>一、运行期自动捕获的客观冲突（立场/时间/所有权）</h3>
    <table><thead><tr><th>回次</th><th>类别</th><th>触发事件</th><th>状态机判定</th></tr></thead><tbody>{conflict_rows}</tbody></table>
    <h3>二、第五回判词契约 · 合卷机器自动核验（{po_n} 验谶 / {pf_n} 违谶）</h3>
    <table><thead><tr><th>判词</th><th>判定</th><th>终态比对依据</th></tr></thead><tbody>{panci_rows}</tbody></table>
    <h3>三、断头悬案（前 80 回埋下、第 120 回合卷未销账）</h3>
    <table><thead><tr><th>起因回</th><th>因果名称</th><th>状态</th></tr></thead><tbody>{dangling_rows}</tbody></table>
  </section>
  <section id="trials">
    <h2>🧪 反事实试演（删去单条事件后的穿帮定位）</h2>
    {trial_html}
  </section>
  <section id="chapters">
    <h2>📖 全书 120 回 · 逐回正文与可执行事件</h2>
    {chapters_html}
  </section>
</main>
</body>
</html>
"##,
        toc = toc_html,
        cmds = report.执行指令数,
        closed_n = closed.len(),
        dangling_n = dangling.len(),
        conf_n = report.运行期冲突.len(),
        po_n = panci_ok,
        pf_n = panci_fail,
        conflict_rows = conflict_rows,
        panci_rows = panci_rows,
        dangling_rows = dangling_rows,
        trial_html = trial_html,
        chapters_html = chapters_html,
    )
}
