#![allow(unused_imports)]
//! 百二十回章回模块总装（前 80 回曹雪芹原笔 + 后 40 回程高本续书）

pub mod v01_ch001_020;
pub mod v02_ch021_040;
pub mod v03_ch041_060;
pub mod v04_ch061_080;
pub mod v05_ch081_100;
pub mod v06_ch101_120;

use crate::dsl::assert_static_contracts;
use crate::state::回目;

pub const 程高百二十回: &[&[回目]] = &[
    v01_ch001_020::卷01,
    v02_ch021_040::卷02,
    v03_ch041_060::卷03,
    v04_ch061_080::卷04,
    v05_ch081_100::卷05,
    v06_ch101_120::卷06,
];

/// 编译期静态校验：120 回连续、无空回、判词无重复设谶
const _: () = assert_static_contracts(程高百二十回);
