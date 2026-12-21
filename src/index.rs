//! 全书统计、全文检索、人物档案与章回查询索引（供 CLI / HTML / EPUB 共享）

use crate::audit::审计报告;
use crate::state::{人物, 信物, 回目, 居所, 状态, 物态, 流转记录, 事件, 全部人物};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Debug, Clone)]
pub struct 检索命中 {
    pub 回次: u32,
    pub 回目: &'static str,
    pub 幕号: usize,
    pub 幕题: &'static str,
    pub 命中类型: &'static str,
    pub 摘要: String,
}

#[derive(Debug, Clone)]
pub struct 人物档案 {
    pub 人物: 人物,
    pub 终态: 状态,
    pub 居所: Option<居所>,
    pub 死因: Option<(u32, &'static str)>,
    pub 立誓: Vec<(u32, &'static str, &'static str)>,
    pub 践行: Vec<(u32, &'static str, &'static str)>,
    pub 持有信物: Vec<信物>,
    pub 相关流转: Vec<流转记录>,
    pub 出场回次: Vec<u32>,
    pub 事件数: usize,
}

/// 返回 `(回数, 幕数, 事件数, 正文字数)`（正文字数含标点）
pub fn 全书统计(volumes: &[&[回目]]) -> (usize, usize, usize, usize) {
    let mut chapters = 0usize;
    let mut scenes = 0usize;
    let mut events = 0usize;
    let mut chars = 0usize;
    for vol in volumes {
        for ch in *vol {
            chapters += 1;
            scenes += ch.幕列.len();
            for scene in ch.幕列 {
                events += scene.事件列.len();
                chars += scene.正文.chars().count();
            }
        }
    }
    (chapters, scenes, events, chars)
}

/// 解析 `"27"`、`"27..31"`、`"27..=31"` 或 `"all"`
pub fn 按回查询<'a>(volumes: &'a [&'a [回目]], spec: &str) -> Result<Vec<&'a 回目>, String> {
    let all: Vec<&'a 回目> = volumes.iter().flat_map(|v| v.iter()).collect();
    let total = all.len() as u32;
    let trimmed = spec.trim();
    if trimmed.is_empty() {
        return Ok(all.into_iter().take(1).collect());
    }
    if trimmed == "all" {
        return Ok(all);
    }
    let (lo_s, hi_s) = if let Some((a, b)) = trimmed.split_once("..=") {
        (a, b)
    } else if let Some((a, b)) = trimmed.split_once("..") {
        (a, b)
    } else {
        (trimmed, trimmed)
    };
    let parse_ch = |s: &str| -> Result<u32, String> {
        let n = s
            .trim()
            .parse::<u32>()
            .map_err(|_| format!("请输入有效的回次（1 到 {}），而非「{}」", total, s))?;
        if (1..=total).contains(&n) {
            Ok(n)
        } else {
            Err(format!("回次超出范围：请输入 1 到 {}", total))
        }
    };
    let lo = parse_ch(lo_s)?;
    let hi = parse_ch(hi_s)?;
    if lo > hi {
        return Err("起始回次不得大于结束回次".to_string());
    }
    Ok(all
        .into_iter()
        .filter(|ch| ch.回次 >= lo && ch.回次 <= hi)
        .collect())
}

/// 检索回目、幕题、正文与 Rust 事件源码
pub fn 检索全文(volumes: &[&[回目]], keyword: &str) -> Vec<检索命中> {
    let kw = keyword.trim();
    if kw.is_empty() {
        return Vec::new();
    }
    let mut hits = Vec::new();
    for vol in volumes {
        for ch in *vol {
            if ch.标题.contains(kw) {
                hits.push(检索命中 {
                    回次: ch.回次,
                    回目: ch.标题,
                    幕号: 0,
                    幕题: "",
                    命中类型: "回目",
                    摘要: ch.标题.to_string(),
                });
            }
            for (si, scene) in ch.幕列.iter().enumerate() {
                if scene.标题.contains(kw) {
                    hits.push(检索命中 {
                        回次: ch.回次,
                        回目: ch.标题,
                        幕号: si + 1,
                        幕题: scene.标题,
                        命中类型: "幕题",
                        摘要: scene.标题.to_string(),
                    });
                }
                if scene.正文.contains(kw) {
                    hits.push(检索命中 {
                        回次: ch.回次,
                        回目: ch.标题,
                        幕号: si + 1,
                        幕题: scene.标题,
                        命中类型: "正文",
                        摘要: scene.正文.to_string(),
                    });
                }
                for (ei, &src) in scene.源码列.iter().enumerate() {
                    if src.contains(kw) {
                        hits.push(检索命中 {
                            回次: ch.回次,
                            回目: ch.标题,
                            幕号: si + 1,
                            幕题: scene.标题,
                            命中类型: "事件",
                            摘要: format!("#{}: {}", ei + 1, src),
                        });
                    }
                }
            }
        }
    }
    hits
}

/// 构建全书全部人物的结构化档案
pub fn 构建人物档案(volumes: &[&[回目]], report: &审计报告) -> Vec<人物档案> {
    let mut appearances: BTreeMap<人物, BTreeSet<u32>> = BTreeMap::new();
    let mut event_counts: BTreeMap<人物, usize> = BTreeMap::new();
    let mut deeds: BTreeMap<人物, Vec<(u32, &'static str, &'static str)>> = BTreeMap::new();
    let mut vows: BTreeMap<人物, Vec<(u32, &'static str, &'static str)>> = BTreeMap::new();

    for vol in volumes {
        for ch in *vol {
            for scene in ch.幕列 {
                for &ev in scene.事件列 {
                    for p in ev.涉及人物() {
                        appearances.entry(p).or_default().insert(ch.回次);
                        *event_counts.entry(p).or_insert(0) += 1;
                    }
                    match ev {
                        事件::立誓(p, k, v) => vows.entry(p).or_default().push((ch.回次, k, v)),
                        事件::践行(p, k, v) => deeds.entry(p).or_default().push((ch.回次, k, v)),
                        _ => {}
                    }
                }
            }
        }
    }

    let mut out = Vec::with_capacity(全部人物.len());
    for &p in 全部人物 {
        let 终态 = *report.终态.人物状态.get(&p).unwrap_or(&状态::在世);
        let 居所 = report.终态.居所账.get(&p).copied();
        let 死因 = report.终态.死因账.get(&p).copied();
        let 持有信物: Vec<信物> = report
            .终态
            .信物账
            .iter()
            .filter_map(|(&item, st)| match st {
                物态::持有(owner) if *owner == p => Some(item),
                _ => None,
            })
            .collect();
        let p_name = format!("{p}");
        let 相关流转: Vec<流转记录> = report
            .终态
            .流转日志
            .iter()
            .filter(|log| log.说明.contains(&p_name))
            .cloned()
            .collect();
        let 出场回次: Vec<u32> = appearances
            .get(&p)
            .map(|s| s.iter().copied().collect())
            .unwrap_or_default();
        out.push(人物档案 {
            人物: p,
            终态,
            居所,
            死因,
            立誓: vows.remove(&p).unwrap_or_default(),
            践行: deeds.remove(&p).unwrap_or_default(),
            持有信物,
            相关流转,
            出场回次,
            事件数: *event_counts.get(&p).unwrap_or(&0),
        });
    }
    out
}

pub fn 格式化章回正文(ch: &回目, with_events: bool) -> String {
    let part = if ch.回次 <= 80 { "前八十回" } else { "后四十回" };
    let mut s = format!("=== 第{}回　{}（{}） ===\n", ch.回次, ch.标题, part);
    for (si, scene) in ch.幕列.iter().enumerate() {
        s.push_str(&format!("\n【第{}幕 · {}】\n{}\n", si + 1, scene.标题, scene.正文));
        if with_events {
            for (ei, src) in scene.源码列.iter().enumerate() {
                s.push_str(&format!("  [{}] {}\n", ei + 1, src));
            }
        }
    }
    s
}
