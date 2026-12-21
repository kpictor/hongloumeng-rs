//! 中文声明式章回宏与编译期静态契约校验

use crate::state::{回目, 事件};

#[macro_export]
macro_rules! 幕 {
    ($title:expr, [ $($ev:expr),* $(,)? ], $prose:expr) => {
        $crate::state::幕次 {
            标题: $title,
            事件列: &[ $($ev),* ],
            源码列: &[ $(stringify!($ev)),* ],
            正文: $prose,
        }
    };
}

#[macro_export]
macro_rules! 回 {
    ($num:expr, $title:expr, $($scene:expr),+ $(,)?) => {
        $crate::state::回目 {
            回次: $num,
            标题: $title,
            幕列: &[ $($scene),+ ],
        }
    };
}

/// 编译期静态校验（`const fn`）：
/// 1. 强制检查全书 1..=120 回连续无缺漏、无重号；
/// 2. 强制检查每一回至少有 1 幕且至少有 1 条客观事件（保证各回均具叙事事件）；
/// 3. 强制检查 `设谶` 判词不可重复注册。
pub const fn assert_static_contracts(volumes: &[&[回目]]) {
    let mut expected_ch: u32 = 1;
    let mut panci_mask: u32 = 0;

    let mut vi = 0;
    while vi < volumes.len() {
        let vol = volumes[vi];
        let mut ci = 0;
        while ci < vol.len() {
            let ch = &vol[ci];
            if ch.回次 != expected_ch {
                panic!("编译期错误：章回编号不连续（须为 1..=120）");
            }
            if ch.幕列.is_empty() {
                panic!("编译期错误：存在无幕次的空回");
            }
            let mut ch_events: usize = 0;
            let mut si = 0;
            while si < ch.幕列.len() {
                let scene = &ch.幕列[si];
                ch_events += scene.事件列.len();
                let mut ei = 0;
                while ei < scene.事件列.len() {
                    if let 事件::设谶(p, _) = scene.事件列[ei] {
                        let bit = 1u32 << (p as u32);
                        if (panci_mask & bit) != 0 {
                            panic!("编译期错误：同一判词契约不可重复设谶");
                        }
                        panci_mask |= bit;
                    }
                    ei += 1;
                }
                si += 1;
            }
            if ch_events == 0 {
                panic!("编译期错误：存在零事件的空回，请补全客观事件");
            }
            expected_ch += 1;
            ci += 1;
        }
        vi += 1;
    }

    if expected_ch != 121 {
        panic!("编译期错误：全书总回数必须为 120 回");
    }
}
