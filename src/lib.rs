//! `hongloumeng-rs`：用 Rust 重写百二十回《红楼梦》｜纯客观事件状态机与因果/判词自动校验

#![allow(non_camel_case_types, non_snake_case)]

pub mod audit;
pub mod chapters;
pub mod dsl;
pub mod html;
pub mod state;

pub use audit::{运行审计, 查看回末状态, 审计模式, 审计报告};
pub use chapters::程高百二十回;
pub use html::生成离线阅读器;
pub use state::{人物, 信物, 居所, 状态, 判词, 世运态, 事件, 回目, 幕次, 冲突记录, 判词核验项, 红楼状态};
