//! 双模审计与反事实试演引擎

use crate::state::{回目, 冲突记录, 判词, 判词核验项, 红楼状态};
use std::collections::BTreeSet;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum 审计模式 {
    CollectChengGao,
    StrictContract,
}

#[derive(Debug, Clone)]
pub struct 审计报告 {
    pub 模式: 审计模式,
    pub 执行回数: u32,
    pub 执行指令数: usize,
    pub 终态: 红楼状态,
    pub 运行期冲突: Vec<冲突记录>,
    pub 判词核验: Vec<判词核验项>,
    pub 是否严丝合缝: bool,
}

#[derive(Debug, Clone)]
pub struct 回末快照 {
    pub 回次: u32,
    pub 状态: 红楼状态,
}

#[derive(Debug, Clone)]
pub struct 试演差异 {
    pub 回次: u32,
    pub 幕号: usize,
    pub 指令号: usize,
    pub 源码: String,
    pub 执行指令数: usize,
    pub 新增冲突: Vec<冲突记录>,
    pub 消除冲突: Vec<冲突记录>,
    pub 判词变化: Vec<(判词, bool, bool, String)>,
    pub 新增断头因果: Vec<&'static str>,
    pub 消除断头因果: Vec<&'static str>,
    pub 泪债余额: u32,
    pub 结论摘要: String,
}

pub fn 运行审计(
    volumes: &[&[回目]],
    mode: 审计模式,
    omit: Option<(u32, usize, usize)>,
) -> 审计报告 {
    let mut state = 红楼状态::新建();
    let mut conflicts = Vec::new();
    let mut executed = 0usize;
    let mut last_ch = 0u32;

    'outer: for vol in volumes {
        for ch in *vol {
            last_ch = ch.回次;
            for (si, scene) in ch.幕列.iter().enumerate() {
                let 幕号 = si + 1;
                for (ei, &ev) in scene.事件列.iter().enumerate() {
                    let 指令号 = ei + 1;
                    if omit == Some((ch.回次, 幕号, 指令号)) {
                        continue;
                    }
                    executed += 1;
                    if let Err((类别, 原因)) = state.执行(ch.回次, ev) {
                        conflicts.push(冲突记录 {
                            回次: ch.回次,
                            幕号,
                            指令号,
                            源码: scene.源码列[ei].to_string(),
                            类别,
                            原因,
                        });
                        if mode == 审计模式::StrictContract {
                            break 'outer;
                        }
                    }
                }
            }
        }
    }

    let panci = state.核验全部判词();
    let panci_fail = panci.iter().filter(|x| !x.通过).count();
    let dangling = state.未了因果列表().len();
    let 是否严丝合缝 = conflicts.is_empty() && panci_fail == 0 && dangling == 0 && state.泪债余额 == 0;

    审计报告 {
        模式: mode,
        执行回数: last_ch,
        执行指令数: executed,
        终态: state,
        运行期冲突: conflicts,
        判词核验: panci,
        是否严丝合缝,
    }
}

pub fn 查看回末状态(volumes: &[&[回目]], target_ch: u32) -> 红楼状态 {
    let mut state = 红楼状态::新建();
    for vol in volumes {
        for ch in *vol {
            if ch.回次 > target_ch {
                return state;
            }
            for scene in ch.幕列 {
                for &ev in scene.事件列 {
                    let _ = state.执行(ch.回次, ev);
                }
            }
        }
    }
    state
}

/// 单趟重放生成第 1..=120 回全部回末状态快照
pub fn 生成逐回快照(volumes: &[&[回目]]) -> Vec<回末快照> {
    let mut state = 红楼状态::新建();
    let mut out = Vec::with_capacity(120);
    for vol in volumes {
        for ch in *vol {
            for scene in ch.幕列 {
                for &ev in scene.事件列 {
                    let _ = state.执行(ch.回次, ev);
                }
            }
            out.push(回末快照 {
                回次: ch.回次,
                状态: state.clone(),
            });
        }
    }
    out
}

pub fn 查找指令源码(volumes: &[&[回目]], omit: (u32, usize, usize)) -> Option<&'static str> {
    for vol in volumes {
        for ch in *vol {
            if ch.回次 == omit.0 {
                let scene = ch.幕列.get(omit.1.checked_sub(1)?)?;
                return scene.源码列.get(omit.2.checked_sub(1)?).copied();
            }
        }
    }
    None
}

fn conflict_key(c: &冲突记录) -> (u32, usize, usize, &'static str, &str) {
    (c.回次, c.幕号, c.指令号, c.类别, c.源码.as_str())
}

/// 比较删去单步事件后与基准全书审计结果的完整差异
pub fn 试演单步(
    volumes: &[&[回目]],
    baseline: &审计报告,
    omit: (u32, usize, usize),
) -> 试演差异 {
    let source = 查找指令源码(volumes, omit).unwrap_or("(未定位到该指令)");
    let trial = 运行审计(volumes, 审计模式::CollectChengGao, Some(omit));

    let base_keys: BTreeSet<_> = baseline.运行期冲突.iter().map(conflict_key).collect();
    let trial_keys: BTreeSet<_> = trial.运行期冲突.iter().map(conflict_key).collect();

    let 新增冲突: Vec<冲突记录> = trial
        .运行期冲突
        .iter()
        .filter(|c| !base_keys.contains(&conflict_key(c)))
        .cloned()
        .collect();
    let 消除冲突: Vec<冲突记录> = baseline
        .运行期冲突
        .iter()
        .filter(|c| !trial_keys.contains(&conflict_key(c)))
        .cloned()
        .collect();

    let mut 判词变化 = Vec::new();
    for bp in &baseline.判词核验 {
        match trial.判词核验.iter().find(|tp| tp.判词 == bp.判词) {
            Some(tp) if tp.通过 != bp.通过 => {
                判词变化.push((bp.判词, bp.通过, tp.通过, tp.机器判定说明.clone()));
            }
            None => {
                判词变化.push((bp.判词, bp.通过, false, "该判词契约未再注册".to_string()));
            }
            _ => {}
        }
    }

    let base_dangling: BTreeSet<&'static str> = baseline
        .终态
        .未了因果列表()
        .into_iter()
        .map(|r| r.名称)
        .collect();
    let trial_dangling: BTreeSet<&'static str> = trial
        .终态
        .未了因果列表()
        .into_iter()
        .map(|r| r.名称)
        .collect();

    let 新增断头因果: Vec<&'static str> =
        trial_dangling.difference(&base_dangling).copied().collect();
    let 消除断头因果: Vec<&'static str> =
        base_dangling.difference(&trial_dangling).copied().collect();

    let mut parts = Vec::new();
    if !新增冲突.is_empty() {
        let first = &新增冲突[0];
        parts.push(format!(
            "新增 {} 处运行期冲突（首处：第{}回 [{}] {}）",
            新增冲突.len(),
            first.回次,
            first.类别,
            first.原因
        ));
    }
    if !消除冲突.is_empty() {
        let first = &消除冲突[0];
        parts.push(format!(
            "消除 {} 处基准冲突（如第{}回 [{}]）",
            消除冲突.len(),
            first.回次,
            first.类别
        ));
    }
    if !判词变化.is_empty() {
        let descs: Vec<String> = 判词变化
            .iter()
            .map(|(p, b, t, _)| {
                format!(
                    "{}: {}->{}",
                    p,
                    if *b { "验" } else { "违" },
                    if *t { "验" } else { "违" }
                )
            })
            .collect();
        parts.push(format!("判词核验变动 {} 项（{}）", 判词变化.len(), descs.join("、")));
    }
    if !新增断头因果.is_empty() {
        parts.push(format!("新增悬置伏笔：{}", 新增断头因果.join("、")));
    }
    if !消除断头因果.is_empty() {
        parts.push(format!("消除悬置伏笔：{}", 消除断头因果.join("、")));
    }
    if trial.终态.泪债余额 != baseline.终态.泪债余额 {
        parts.push(format!(
            "终局泪债余额 {} -> {}",
            baseline.终态.泪债余额, trial.终态.泪债余额
        ));
    }

    let 结论摘要 = if parts.is_empty() {
        format!(
            "未引发新增运行期冲突（基准 {} 处状态抵牾与 {} 项判词偏离维持不变）",
            baseline.运行期冲突.len(),
            baseline.判词核验.iter().filter(|p| !p.通过).count()
        )
    } else {
        parts.join("；")
    };

    试演差异 {
        回次: omit.0,
        幕号: omit.1,
        指令号: omit.2,
        源码: source.to_string(),
        执行指令数: trial.执行指令数,
        新增冲突,
        消除冲突,
        判词变化,
        新增断头因果,
        消除断头因果,
        泪债余额: trial.终态.泪债余额,
        结论摘要,
    }
}
