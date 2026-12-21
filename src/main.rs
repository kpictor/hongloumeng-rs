//! 零外部依赖 CLI：cheng-gao / strict / omit / html / threads / panci / transfers / state / toc / trace

#![allow(non_camel_case_types, non_snake_case)]

use hongloumeng_rs::{运行审计, 查看回末状态, 生成离线阅读器, 审计模式, 程高百二十回};
use std::env;

fn print_usage() {
    println!("《红楼梦》Rust 纯客观状态机与因果校验 CLI（零外部依赖）");
    println!("用法：");
    println!("  cargo run -- cheng-gao           跑完 1–120 回，自动算清闭环/断头/冲突与判词核验");
    println!("  cargo run -- strict              严丝合缝模式：遇第一处运行期冲突即停机");
    println!("  cargo run -- omit <回.幕.指令>    反事实试演（如 34.1.2），探测后文穿帮");
    println!("  cargo run -- html > book.html    生成单文件离线交互阅读与试演器");
    println!("  cargo run -- threads [关键词]     反查因果起因与了结");
    println!("  cargo run -- panci               查看第 5 回判词合卷机器核验结果");
    println!("  cargo run -- transfers [信物]     查看信物流转轨迹");
    println!("  cargo run -- state <回次>         查看指定回次末的世界状态快照");
    println!("  cargo run -- toc | trace <回次>   查看目录或逐幕 Rust 事件源码");
}

fn main() {
    let args: Vec<String> = env::args().collect();
    let cmd = args.get(1).map(|s| s.as_str()).unwrap_or("cheng-gao");

    match cmd {
        "cheng-gao" => {
            let report = 运行审计(程高百二十回, 审计模式::CollectChengGao, None);
            println!("============================================================");
            println!(" 《红楼梦》百二十回 · Rust 纯客观状态机因果审计报告");
            println!("============================================================");
            println!("执行回数：1..={} 回 | 执行客观事件：{} 条", report.执行回数, report.执行指令数);
            println!("严丝合缝判定：{}", if report.是否严丝合缝 { "PASS" } else { "FAIL（检出断头伏笔、运行期冲突与判词违背）" });
            println!();

            println!("【一、运行期自动捕获的客观冲突（共 {} 处）】", report.运行期冲突.len());
            for c in &report.运行期冲突 {
                println!("  [冲突] {}", c);
            }
            println!();

            let p_ok = report.判词核验.iter().filter(|p| p.通过).count();
            let p_fail = report.判词核验.len() - p_ok;
            println!("【二、第五回判词契约 · 合卷机器自动核验（{} 通过 / {} 违背）】", p_ok, p_fail);
            for p in &report.判词核验 {
                let tag = if p.通过 { "验谶" } else { "违谶" };
                println!("  [{}] {:?} -> {}", tag, p.判词, p.机器判定说明);
            }
            println!();

            let dangling = report.终态.未了因果列表();
            println!("【三、断头悬案 / 未了因果（共 {} 条，均埋于前 80 回）】", dangling.len());
            for d in &dangling {
                println!("  [断头] 第{:>3}回起（推进{}次）| {}", d.起因回, d.推进次数, d.名称);
            }
            println!();

            let closed = report.终态.已结因果列表();
            println!("【四、已闭环因果（共 {} 条）】", closed.len());
            for r in &closed {
                println!("  [闭环] 第{:>3}回 -> 第{:>3}回 | {} => {}", r.起因回, r.了结回.unwrap(), r.名称, r.结语.unwrap_or(""));
            }
        }
        "strict" => {
            let report = 运行审计(程高百二十回, 审计模式::StrictContract, None);
            if let Some(first) = report.运行期冲突.first() {
                println!("[STRICT FAIL] 首处运行期客观冲突：{}", first);
            } else {
                println!("[STRICT PASS] 运行期无直接冲突（合卷未了因果：{}）", report.终态.未了因果列表().len());
            }
        }
        "omit" => {
            let spec = args.get(2).map(|s| s.as_str()).unwrap_or("34.1.2");
            let parts: Vec<usize> = spec.split('.').filter_map(|p| p.parse().ok()).collect();
            if parts.len() != 3 {
                eprintln!("格式错误，请使用 <回>.<幕>.<指令>，如 34.1.2");
                return;
            }
            let omit = (parts[0] as u32, parts[1], parts[2]);
            let report = 运行审计(程高百二十回, 审计模式::CollectChengGao, Some(omit));
            println!("[试演] 跳过第{}回第{}幕第{}条指令后，共捕获 {} 处运行期冲突：", omit.0, omit.1, omit.2, report.运行期冲突.len());
            for c in &report.运行期冲突 {
                println!("  -> {}", c);
            }
        }
        "html" => {
            print!("{}", 生成离线阅读器(程高百二十回));
        }
        "threads" => {
            let kw = args.get(2).map(|s| s.as_str()).unwrap_or("");
            let report = 运行审计(程高百二十回, 审计模式::CollectChengGao, None);
            for r in report.终态.因果账.values() {
                if kw.is_empty() || r.名称.contains(kw) {
                    match r.了结回 {
                        Some(end) => println!("[闭环] 第{:>3}回 -> 第{:>3}回 | {} ({})", r.起因回, end, r.名称, r.结语.unwrap_or("")),
                        None => println!("[断头] 第{:>3}回 ->  未了  | {}", r.起因回, r.名称),
                    }
                }
            }
        }
        "panci" => {
            let report = 运行审计(程高百二十回, 审计模式::CollectChengGao, None);
            for p in &report.判词核验 {
                println!("[{}] {:?} => {}", if p.通过 { "验谶" } else { "违谶" }, p.判词, p.机器判定说明);
            }
        }
        "transfers" => {
            let kw = args.get(2).map(|s| s.as_str()).unwrap_or("");
            let report = 运行审计(程高百二十回, 审计模式::CollectChengGao, None);
            for log in &report.终态.流转日志 {
                let name = format!("{}", log.信物);
                if kw.is_empty() || name.contains(kw) {
                    println!("第{:>3}回 | {} | {}", log.回次, name, log.说明);
                }
            }
        }
        "state" => {
            let ch: u32 = args.get(2).and_then(|s| s.parse().ok()).unwrap_or(80);
            let st = 查看回末状态(程高百二十回, ch);
            println!("=== 第 {} 回末世界状态快照 ===", ch);
            println!("世运：{:?} | 黛玉泪债余额：{}", st.当前世运, st.泪债余额);
            println!("未了因果数：{}", st.未了因果列表().len());
            println!("信物账：{:?}", st.信物账);
        }
        "toc" => {
            for vol in 程高百二十回 {
                for ch in *vol {
                    println!("第{:>3}回 | {}", ch.回次, ch.标题);
                }
            }
        }
        "trace" => {
            let target: u32 = args.get(2).and_then(|s| s.parse().ok()).unwrap_or(97);
            for vol in 程高百二十回 {
                for ch in *vol {
                    if ch.回次 == target {
                        println!("第{}回 {}", ch.回次, ch.标题);
                        for (i, s) in ch.幕列.iter().enumerate() {
                            println!("  第{}幕「{}」：{}", i + 1, s.标题, s.正文);
                            for (j, src) in s.源码列.iter().enumerate() {
                                println!("    [{}] {}", j + 1, src);
                            }
                        }
                    }
                }
            }
        }
        _ => print_usage(),
    }
}
