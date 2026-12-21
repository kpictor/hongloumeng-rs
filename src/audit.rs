//! 双模审计与反事实试演引擎

use crate::state::{回目, 冲突记录, 判词核验项, 红楼状态};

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
