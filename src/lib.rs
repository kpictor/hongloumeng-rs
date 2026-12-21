//! `hongloumeng-rs`：《红楼梦》百二十回形式化叙事状态机与因果连续性验证系统
//!
//! 本库严格保持零外部依赖（仅依赖 Rust 标准库 `std`），整合编译期静态契约校验、
//! 运行期状态重放、反事实干预实验、单文件离线交互审校页面与 EPUB 3 电子书导出。
//!
//! # 示例
//!
//! ## 全书形式化审计：前八十回零运行期冲突，后四十回自动检出 3 处状态抵牾与 5 项判词偏离
//!
//! ```
//! use hongloumeng_rs::{运行审计, 审计模式, 程高百二十回};
//!
//! let report = 运行审计(程高百二十回, 审计模式::CollectChengGao, None);
//! assert!(report.运行期冲突.iter().all(|c| c.回次 >= 81));
//! assert_eq!(report.运行期冲突.len(), 3);
//! assert_eq!(report.判词核验.iter().filter(|p| !p.通过).count(), 5);
//! ```
//!
//! ## 回末状态快照与反事实干预实验
//!
//! ```
//! use hongloumeng_rs::{查看回末状态, 运行审计, 审计模式, 试演单步, 程高百二十回, 信物};
//! use hongloumeng_rs::state::物态;
//!
//! let ch80 = 查看回末状态(程高百二十回, 80);
//! assert_eq!(ch80.泪债余额, 1);
//! assert_eq!(ch80.信物账.get(&信物::旧帕二方), Some(&物态::持有(hongloumeng_rs::人物::黛玉)));
//!
//! let baseline = 运行审计(程高百二十回, 审计模式::CollectChengGao, None);
//! let diff = 试演单步(程高百二十回, &baseline, (34, 1, 2));
//! assert!(diff.新增冲突.iter().any(|c| c.回次 == 97));
//! ```

#![allow(non_camel_case_types, non_snake_case)]

pub mod audit;
pub mod chapters;
pub mod dsl;
pub mod epub;
pub mod html;
pub mod index;
pub mod state;

pub use audit::{回末快照, 审计报告, 审计模式, 查看回末状态, 生成逐回快照, 试演单步, 试演差异, 运行审计};
pub use chapters::程高百二十回;
pub use epub::生成电子书;
pub use html::生成离线阅读器;
pub use state::{
    世运态, 事件, 人物, 全部人物, 全部信物, 全部判词, 信物, 判词, 判词核验项, 冲突记录, 回目, 居所,
    幕次, 流转记录, 物态, 状态, 红楼状态,
};
