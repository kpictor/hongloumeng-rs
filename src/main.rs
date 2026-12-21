//! 零外部依赖 CLI：cheng-gao / strict / verify / read / <回次> / trace / find / person / omit / state / transfers / threads / panci / toc / html / epub

#![allow(non_camel_case_types, non_snake_case)]

use hongloumeng_rs::index::{全书统计, 按回查询, 格式化章回正文, 构建人物档案, 检索全文};
use hongloumeng_rs::{
    审计模式, 程高百二十回, 人物, 查看回末状态, 生成电子书, 生成离线阅读器, 试演单步, 运行审计,
};
use std::env;
use std::io::{self, IsTerminal, Write};
use std::process::ExitCode;

const HELP: &str = r#"《红楼梦》Rust 纯客观状态机与因果校验 CLI（零外部依赖）
用法：
  hongloumeng-rs [cheng-gao]        跑完 1–120 回，自动算清闭环/断头/冲突与判词核验
  hongloumeng-rs strict             严丝合缝模式：遇第一处运行期冲突即停机
  hongloumeng-rs verify             输出全书体量统计与核心契约核验汇总
  hongloumeng-rs <回次>             阅读指定回次正文（如 27）
  hongloumeng-rs read <范围|all>    连读正文（如 27..31、27..=31 或 all）
  hongloumeng-rs trace <回次|范围>  逐幕对照正文与 Rust 客观事件源码
  hongloumeng-rs find <关键词>      检索回目、幕题、正文与事件源码
  hongloumeng-rs person <人物>      查询人物终态、居所、立誓、信物与出场回次
  hongloumeng-rs omit <回.幕.指令>  反事实试演（如 34.1.2），对比冲突与判词变化
  hongloumeng-rs state <回次>       查看指定回次末的世界状态快照
  hongloumeng-rs transfers [信物]   查看信物流转轨迹
  hongloumeng-rs threads [关键词]   反查因果起因与了结
  hongloumeng-rs panci              查看 13 条判词合卷机器核验结果
  hongloumeng-rs toc                查看百二十回目总录
  hongloumeng-rs html > book.html   生成单文件离线交互阅读器与红楼演算图谱
  hongloumeng-rs epub > book.epub   生成零依赖 EPUB 3 电子书
  hongloumeng-rs help               显示本帮助"#;

fn run_cli(args: &[String]) -> Result<(), String> {
    let cmd = args.first().map(|s| s.as_str()).unwrap_or("cheng-gao");
    let arg = args.get(1).map(|s| s.as_str()).unwrap_or("");
    let mut out = io::BufWriter::new(io::stdout().lock());

    let res: Result<(), String> = (|| {
        if cmd.bytes().all(|b| b.is_ascii_digit()) && !cmd.is_empty() {
            let chapters = 按回查询(程高百二十回, cmd)?;
            for ch in chapters {
                writeln!(out, "{}", 格式化章回正文(ch, false)).map_err(|e| e.to_string())?;
            }
            return Ok(());
        }

        match cmd {
            "help" | "--help" | "-h" => {
                writeln!(out, "{HELP}").map_err(|e| e.to_string())?;
            }
            "cheng-gao" => {
                let report = 运行审计(程高百二十回, 审计模式::CollectChengGao, None);
                let (ch_n, sc_n, ev_n, char_n) = 全书统计(程高百二十回);
                writeln!(out, "============================================================")
                    .map_err(|e| e.to_string())?;
                writeln!(out, " 《红楼梦》百二十回 · Rust 纯客观状态机因果审计报告")
                    .map_err(|e| e.to_string())?;
                writeln!(out, "============================================================")
                    .map_err(|e| e.to_string())?;
                writeln!(
                    out,
                    "体量：{} 回 · {} 幕 · {} 条客观事件 · 正文 {} 字符（含标点）",
                    ch_n, sc_n, ev_n, char_n
                )
                .map_err(|e| e.to_string())?;
                writeln!(
                    out,
                    "严丝合缝判定：{}",
                    if report.是否严丝合缝 {
                        "PASS"
                    } else {
                        "FAIL（检出断头伏笔、运行期冲突与判词违背）"
                    }
                )
                .map_err(|e| e.to_string())?;
                writeln!(out).map_err(|e| e.to_string())?;

                writeln!(
                    out,
                    "【一、运行期自动捕获的客观冲突（共 {} 处）】",
                    report.运行期冲突.len()
                )
                .map_err(|e| e.to_string())?;
                for c in &report.运行期冲突 {
                    writeln!(out, "  [冲突] {}", c).map_err(|e| e.to_string())?;
                }
                writeln!(out).map_err(|e| e.to_string())?;

                let p_ok = report.判词核验.iter().filter(|p| p.通过).count();
                let p_fail = report.判词核验.len() - p_ok;
                writeln!(
                    out,
                    "【二、第五回判词契约 · 合卷机器自动核验（{} 通过 / {} 违背）】",
                    p_ok, p_fail
                )
                .map_err(|e| e.to_string())?;
                for p in &report.判词核验 {
                    let tag = if p.通过 { "验谶" } else { "违谶" };
                    writeln!(out, "  [{}] {:?} -> {}", tag, p.判词, p.机器判定说明)
                        .map_err(|e| e.to_string())?;
                }
                writeln!(out).map_err(|e| e.to_string())?;

                let dangling = report.终态.未了因果列表();
                writeln!(
                    out,
                    "【三、断头悬案 / 未了因果（共 {} 条，均埋于前 80 回）】",
                    dangling.len()
                )
                .map_err(|e| e.to_string())?;
                for d in &dangling {
                    writeln!(
                        out,
                        "  [断头] 第{:>3}回起（推进{}次）| {}",
                        d.起因回, d.推进次数, d.名称
                    )
                    .map_err(|e| e.to_string())?;
                }
                writeln!(out).map_err(|e| e.to_string())?;

                let closed = report.终态.已结因果列表();
                writeln!(out, "【四、已闭环因果（共 {} 条）】", closed.len())
                    .map_err(|e| e.to_string())?;
                for r in &closed {
                    writeln!(
                        out,
                        "  [闭环] 第{:>3}回 -> 第{:>3}回 | {} => {}",
                        r.起因回,
                        r.了结回.unwrap(),
                        r.名称,
                        r.结语.unwrap_or("")
                    )
                    .map_err(|e| e.to_string())?;
                }
            }
            "strict" => {
                let report = 运行审计(程高百二十回, 审计模式::StrictContract, None);
                if let Some(first) = report.运行期冲突.first() {
                    writeln!(out, "[STRICT FAIL] 首处运行期客观冲突：{}", first)
                        .map_err(|e| e.to_string())?;
                } else {
                    writeln!(
                        out,
                        "[STRICT PASS] 运行期无直接冲突（合卷未了因果：{}）",
                        report.终态.未了因果列表().len()
                    )
                    .map_err(|e| e.to_string())?;
                }
            }
            "verify" => {
                let report = 运行审计(程高百二十回, 审计模式::CollectChengGao, None);
                let (ch_n, sc_n, ev_n, char_n) = 全书统计(程高百二十回);
                let front_conflicts = report.运行期冲突.iter().filter(|c| c.回次 <= 80).count();
                let back_conflicts = report.运行期冲突.iter().filter(|c| c.回次 >= 81).count();
                let p_ok = report.判词核验.iter().filter(|p| p.通过).count();
                let p_fail = report.判词核验.len() - p_ok;
                writeln!(
                    out,
                    "{} 回 · {} 幕 · {} 条客观事件 · 正文 {} 字符（含标点）",
                    ch_n, sc_n, ev_n, char_n
                )
                .map_err(|e| e.to_string())?;
                writeln!(
                    out,
                    "{} 位人物 · {} 件信物 · {} 条因果（{} 闭环 / {} 断头）",
                    hongloumeng_rs::全部人物.len(),
                    hongloumeng_rs::全部信物.len(),
                    report.终态.因果账.len(),
                    report.终态.已结因果列表().len(),
                    report.终态.未了因果列表().len()
                )
                .map_err(|e| e.to_string())?;
                writeln!(
                    out,
                    "运行期冲突：前80回 {} 处 / 后40回 {} 处 | 判词核验：{} 验谶 / {} 违谶 | 终局泪债余额：{}",
                    front_conflicts,
                    back_conflicts,
                    p_ok,
                    p_fail,
                    report.终态.泪债余额
                )
                .map_err(|e| e.to_string())?;
                writeln!(out, "终局世运：{}", report.终态.当前世运).map_err(|e| e.to_string())?;
                if ch_n != 120 {
                    return Err("全书未满 120 回".to_string());
                }
            }
            "read" => {
                let spec = if arg.is_empty() { "1" } else { arg };
                let chapters = 按回查询(程高百二十回, spec)?;
                for ch in chapters {
                    writeln!(out, "{}", 格式化章回正文(ch, false)).map_err(|e| e.to_string())?;
                }
            }
            "trace" => {
                let spec = if arg.is_empty() { "97" } else { arg };
                let chapters = 按回查询(程高百二十回, spec)?;
                for ch in chapters {
                    writeln!(out, "{}", 格式化章回正文(ch, true)).map_err(|e| e.to_string())?;
                }
            }
            "find" => {
                if arg.trim().is_empty() {
                    return Err("请输入检索关键词，例如：hongloumeng-rs find 金麒麟".to_string());
                }
                let hits = 检索全文(程高百二十回, arg);
                if hits.is_empty() {
                    writeln!(out, "未找到包含「{}」的内容。", arg.trim())
                        .map_err(|e| e.to_string())?;
                } else {
                    writeln!(out, "共命中 {} 处（关键词「{}」）：", hits.len(), arg.trim())
                        .map_err(|e| e.to_string())?;
                    for h in hits {
                        if h.幕号 == 0 {
                            writeln!(out, "  [{}] 第{:>3}回 | {}", h.命中类型, h.回次, h.摘要)
                                .map_err(|e| e.to_string())?;
                        } else {
                            writeln!(
                                out,
                                "  [{}] 第{:>3}回·第{}幕「{}」| {}",
                                h.命中类型, h.回次, h.幕号, h.幕题, h.摘要
                            )
                            .map_err(|e| e.to_string())?;
                        }
                    }
                }
            }
            "person" => {
                let target: 人物 = arg
                    .parse()
                    .map_err(|e: String| format!("{e}，示例：hongloumeng-rs person 黛玉"))?;
                let report = 运行审计(程高百二十回, 审计模式::CollectChengGao, None);
                let profiles = 构建人物档案(程高百二十回, &report);
                if let Some(p) = profiles.into_iter().find(|x| x.人物 == target) {
                    writeln!(out, "=== 人物档案：{} ===", p.人物).map_err(|e| e.to_string())?;
                    writeln!(
                        out,
                        "终态：{} | 终局居所：{}",
                        p.终态,
                        p.居所
                            .map(|x| format!("{x}"))
                            .unwrap_or_else(|| "未记录".to_string())
                    )
                    .map_err(|e| e.to_string())?;
                    if let Some((ch, cause)) = p.死因 {
                        writeln!(out, "离世：第{}回（{}）", ch, cause).map_err(|e| e.to_string())?;
                    }
                    if !p.立誓.is_empty() {
                        writeln!(out, "立誓：").map_err(|e| e.to_string())?;
                        for (ch, k, v) in &p.立誓 {
                            writeln!(out, "  第{}回 [{}] {}", ch, k, v)
                                .map_err(|e| e.to_string())?;
                        }
                    }
                    if !p.践行.is_empty() {
                        writeln!(out, "践行：").map_err(|e| e.to_string())?;
                        for (ch, k, v) in &p.践行 {
                            writeln!(out, "  第{}回 [{}] {}", ch, k, v)
                                .map_err(|e| e.to_string())?;
                        }
                    }
                    let held = if p.持有信物.is_empty() {
                        "无".to_string()
                    } else {
                        p.持有信物
                            .iter()
                            .map(|x| format!("{x}"))
                            .collect::<Vec<_>>()
                            .join("、")
                    };
                    writeln!(out, "终局持有信物：{}", held).map_err(|e| e.to_string())?;
                    let chs = if p.出场回次.is_empty() {
                        "无".to_string()
                    } else {
                        p.出场回次
                            .iter()
                            .map(|x| x.to_string())
                            .collect::<Vec<_>>()
                            .join(", ")
                    };
                    writeln!(out, "出场回次（共 {} 回 / {} 条事件）：{}", p.出场回次.len(), p.事件数, chs)
                        .map_err(|e| e.to_string())?;
                    if !p.相关流转.is_empty() {
                        writeln!(out, "相关信物流转：").map_err(|e| e.to_string())?;
                        for log in &p.相关流转 {
                            writeln!(out, "  第{:>3}回 | {} | {}", log.回次, log.信物, log.说明)
                                .map_err(|e| e.to_string())?;
                        }
                    }
                }
            }
            "omit" => {
                let spec = if arg.is_empty() { "34.1.2" } else { arg };
                let parts: Vec<usize> = spec.split('.').filter_map(|p| p.parse().ok()).collect();
                if parts.len() != 3 {
                    return Err("格式错误，请使用 <回>.<幕>.<指令>，如 34.1.2".to_string());
                }
                let omit = (parts[0] as u32, parts[1], parts[2]);
                let baseline = 运行审计(程高百二十回, 审计模式::CollectChengGao, None);
                let diff = 试演单步(程高百二十回, &baseline, omit);
                writeln!(
                    out,
                    "[试演] 跳过第{}回第{}幕第{}条指令：{}",
                    diff.回次, diff.幕号, diff.指令号, diff.源码
                )
                .map_err(|e| e.to_string())?;
                writeln!(out, "结论：{}", diff.结论摘要).map_err(|e| e.to_string())?;
                for c in &diff.新增冲突 {
                    writeln!(out, "  [+新增冲突] {}", c).map_err(|e| e.to_string())?;
                }
                for c in &diff.消除冲突 {
                    writeln!(out, "  [-消除冲突] {}", c).map_err(|e| e.to_string())?;
                }
                for (p, b, t, msg) in &diff.判词变化 {
                    writeln!(
                        out,
                        "  [判词变动] {} ({} -> {})：{}",
                        p,
                        if *b { "验谶" } else { "违谶" },
                        if *t { "验谶" } else { "违谶" },
                        msg
                    )
                    .map_err(|e| e.to_string())?;
                }
                for name in &diff.新增断头因果 {
                    writeln!(out, "  [+新增断头] {}", name).map_err(|e| e.to_string())?;
                }
                for name in &diff.消除断头因果 {
                    writeln!(out, "  [-消除断头] {}", name).map_err(|e| e.to_string())?;
                }
            }
            "html" => {
                write!(out, "{}", 生成离线阅读器(程高百二十回)).map_err(|e| e.to_string())?;
            }
            "epub" => {
                if io::stdout().is_terminal() {
                    return Err(
                        "请将二进制 EPUB 输出重定向到文件，例如：hongloumeng-rs epub > hongloumeng.epub"
                            .to_string(),
                    );
                }
                let bytes = 生成电子书(程高百二十回);
                out.write_all(&bytes).map_err(|e| e.to_string())?;
            }
            "threads" => {
                let kw = arg.trim();
                let report = 运行审计(程高百二十回, 审计模式::CollectChengGao, None);
                for r in report.终态.因果账.values() {
                    if kw.is_empty() || r.名称.contains(kw) {
                        match r.了结回 {
                            Some(end) => writeln!(
                                out,
                                "[闭环] 第{:>3}回 -> 第{:>3}回 | {} ({})",
                                r.起因回,
                                end,
                                r.名称,
                                r.结语.unwrap_or("")
                            )
                            .map_err(|e| e.to_string())?,
                            None => writeln!(out, "[断头] 第{:>3}回 ->  未了  | {}", r.起因回, r.名称)
                                .map_err(|e| e.to_string())?,
                        }
                    }
                }
            }
            "panci" => {
                let report = 运行审计(程高百二十回, 审计模式::CollectChengGao, None);
                for p in &report.判词核验 {
                    writeln!(
                        out,
                        "[{}] {:?} => {}",
                        if p.通过 { "验谶" } else { "违谶" },
                        p.判词,
                        p.机器判定说明
                    )
                    .map_err(|e| e.to_string())?;
                }
            }
            "transfers" => {
                let kw = arg.trim();
                let report = 运行审计(程高百二十回, 审计模式::CollectChengGao, None);
                for log in &report.终态.流转日志 {
                    let name = format!("{}", log.信物);
                    if kw.is_empty() || name.contains(kw) {
                        writeln!(out, "第{:>3}回 | {} | {}", log.回次, name, log.说明)
                            .map_err(|e| e.to_string())?;
                    }
                }
            }
            "state" => {
                let ch: u32 = if arg.is_empty() {
                    80
                } else {
                    arg.parse()
                        .map_err(|_| "请提供 1..=120 的回次数字".to_string())?
                };
                if !(1..=120).contains(&ch) {
                    return Err("请提供 1..=120 的回次数字".to_string());
                }
                let st = 查看回末状态(程高百二十回, ch);
                writeln!(out, "=== 第 {} 回末世界状态快照 ===", ch).map_err(|e| e.to_string())?;
                writeln!(out, "世运：{} | 黛玉泪债余额：{}", st.当前世运, st.泪债余额)
                    .map_err(|e| e.to_string())?;
                writeln!(out, "未了因果数：{}", st.未了因果列表().len())
                    .map_err(|e| e.to_string())?;
                writeln!(out, "信物账：").map_err(|e| e.to_string())?;
                for (item, s) in &st.信物账 {
                    writeln!(out, "  {} -> {}", item, s).map_err(|e| e.to_string())?;
                }
            }
            "toc" => {
                for vol in 程高百二十回 {
                    for ch in *vol {
                        writeln!(out, "第{:>3}回 | {}", ch.回次, ch.标题)
                            .map_err(|e| e.to_string())?;
                    }
                }
            }
            _ => {
                return Err(HELP.to_string());
            }
        }
        Ok(())
    })();

    let flush_res = out.flush().map_err(|e| e.to_string());
    res.and(flush_res)
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    match run_cli(&args) {
        Ok(()) => ExitCode::SUCCESS,
        Err(msg) => {
            if msg.contains("Broken pipe") {
                return ExitCode::SUCCESS;
            }
            eprintln!("{msg}");
            ExitCode::FAILURE
        }
    }
}
