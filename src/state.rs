//! 《红楼梦》纯客观领域模型与状态机
//!
//! 设计原则（第一性原理）：
//! - 全书 120 回只记录客观发生的剧情事件（在场、入住、得物、移交、遗失、寻回、动用、
//!   焚毁、转身、离世、落泪、立誓、践行、记时、核时、世运、设谶、起因、推进、了结）；
//! - 绝不预先在后 40 回手工硬编码“冲突标签”，所有矛盾、断头伏笔与判词违背，
//!   完全由状态机在运行期与合卷校验期自动推算得出。

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::str::FromStr;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum 人物 {
    宝玉,
    黛玉,
    宝钗,
    元春,
    探春,
    湘云,
    妙玉,
    迎春,
    惜春,
    王熙凤,
    巧姐,
    李纨,
    秦可卿,
    贾母,
    王夫人,
    贾政,
    贾琏,
    贾赦,
    贾珍,
    晴雯,
    袭人,
    平儿,
    紫鹃,
    香菱,
    鸳鸯,
    小红,
    贾芸,
    茜雪,
    刘姥姥,
    蒋玉菡,
    柳湘莲,
    尤三姐,
    尤二姐,
    薛蟠,
    甄宝玉,
    卫若兰,
    僧道,
    秦钟,
    贾兰,
    赵姨娘,
    贾环,
    薛姨妈,
    邢夫人,
    夏金桂,
    尤氏,
    贾敬,
    宝琴,
    芳官,
    傻大姐,
}

pub const 全部人物: &[人物] = &[
    人物::宝玉,
    人物::黛玉,
    人物::宝钗,
    人物::元春,
    人物::探春,
    人物::湘云,
    人物::妙玉,
    人物::迎春,
    人物::惜春,
    人物::王熙凤,
    人物::巧姐,
    人物::李纨,
    人物::秦可卿,
    人物::贾母,
    人物::王夫人,
    人物::贾政,
    人物::贾琏,
    人物::贾赦,
    人物::贾珍,
    人物::晴雯,
    人物::袭人,
    人物::平儿,
    人物::紫鹃,
    人物::香菱,
    人物::鸳鸯,
    人物::小红,
    人物::贾芸,
    人物::茜雪,
    人物::刘姥姥,
    人物::蒋玉菡,
    人物::柳湘莲,
    人物::尤三姐,
    人物::尤二姐,
    人物::薛蟠,
    人物::甄宝玉,
    人物::卫若兰,
    人物::僧道,
    人物::秦钟,
    人物::贾兰,
    人物::赵姨娘,
    人物::贾环,
    人物::薛姨妈,
    人物::邢夫人,
    人物::夏金桂,
    人物::尤氏,
    人物::贾敬,
    人物::宝琴,
    人物::芳官,
    人物::傻大姐,
];

impl fmt::Display for 人物 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:?}", self)
    }
}

impl FromStr for 人物 {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let trimmed = s.trim();
        for &p in 全部人物 {
            if format!("{p}") == trimmed {
                return Ok(p);
            }
        }
        Err(format!("未收录人物「{}」", trimmed))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum 信物 {
    通灵宝玉,
    金锁,
    金麒麟,
    旧帕二方,
    黛玉诗稿,
    茜香罗汗巾,
    红麝串,
    雀金裘,
    鸳鸯剑,
    风月宝鉴,
    冷香丸,
    小红遗帕,
    绣春囊,
    虾须镯,
    九龙佩,
}

pub const 全部信物: &[信物] = &[
    信物::通灵宝玉,
    信物::金锁,
    信物::金麒麟,
    信物::旧帕二方,
    信物::黛玉诗稿,
    信物::茜香罗汗巾,
    信物::红麝串,
    信物::雀金裘,
    信物::鸳鸯剑,
    信物::风月宝鉴,
    信物::冷香丸,
    信物::小红遗帕,
    信物::绣春囊,
    信物::虾须镯,
    信物::九龙佩,
];

impl fmt::Display for 信物 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:?}", self)
    }
}

impl FromStr for 信物 {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let trimmed = s.trim();
        for &item in 全部信物 {
            if format!("{item}") == trimmed {
                return Ok(item);
            }
        }
        Err(format!("未收录信物「{}」", trimmed))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum 居所 {
    大荒山,
    太虚幻境,
    荣国府,
    宁国府,
    大观园,
    潇湘馆,
    怡红院,
    蘅芜苑,
    秋爽斋,
    稻香村,
    缀锦楼,
    暖香坞,
    栊翠庵,
    铁槛寺,
    金陵,
    海疆,
    乡间,
    家塾,
    梨香院,
    芦雪广,
    水月庵,
}

impl fmt::Display for 居所 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:?}", self)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum 状态 {
    在世,
    封妃,
    出嫁,
    远嫁,
    守寡,
    休弃,
    失踪,
    出家,
    离世,
}

impl fmt::Display for 状态 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:?}", self)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
#[repr(u32)]
pub enum 判词 {
    总纲_白茫茫大地真干净 = 0,
    黛玉_玉带林中挂 = 1,
    宝钗_金簪雪里埋 = 2,
    元春_虎兕相逢大梦归 = 3,
    探春_千里东风一梦遥 = 4,
    湘云_厮配得才貌仙郎 = 5,
    妙玉_终陷淖泥中 = 6,
    迎春_一载赴黄粱 = 7,
    惜春_独卧青灯古佛旁 = 8,
    熙凤_一从二令三人木 = 9,
    巧姐_偶因济刘氏 = 10,
    李纨_桃李春风结子完 = 11,
    可卿_情天情海幻情身 = 12,
}

pub const 全部判词: &[判词] = &[
    判词::总纲_白茫茫大地真干净,
    判词::黛玉_玉带林中挂,
    判词::宝钗_金簪雪里埋,
    判词::元春_虎兕相逢大梦归,
    判词::探春_千里东风一梦遥,
    判词::湘云_厮配得才貌仙郎,
    判词::妙玉_终陷淖泥中,
    判词::迎春_一载赴黄粱,
    判词::惜春_独卧青灯古佛旁,
    判词::熙凤_一从二令三人木,
    判词::巧姐_偶因济刘氏,
    判词::李纨_桃李春风结子完,
    判词::可卿_情天情海幻情身,
];

impl fmt::Display for 判词 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:?}", self)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum 世运态 {
    鼎盛,
    衰微,
    抄家败落,
    彻底败亡,
    兰桂齐芳复初,
}

impl fmt::Display for 世运态 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            世运态::鼎盛 => "鼎盛",
            世运态::衰微 => "衰微",
            世运态::抄家败落 => "抄家败落",
            世运态::彻底败亡 => "彻底败亡",
            世运态::兰桂齐芳复初 => "兰桂齐芳复初",
        };
        f.write_str(s)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum 事件 {
    /// 人物在某处活动（校验该人物须在世）
    在场(人物, 居所),
    /// 人物迁居某处
    入住(人物, 居所),
    /// 信物首次登记
    得物(信物, 人物),
    /// 信物所有权移交
    移交(信物, 人物, 人物),
    /// 信物遗失
    遗失(信物, 人物),
    /// 信物寻回
    寻回(信物, 人物),
    /// 持有者动用信物
    动用(信物, 人物),
    /// 持有者不可逆地焚毁信物
    焚毁(信物, 人物),
    /// 人物身份/命运状态迁移
    转身(人物, 状态, 状态),
    /// 人物离世（附客观死因描述）
    离世(人物, &'static str),
    /// 绛珠草还泪扣减
    落泪(人物, u32),
    /// 人物立下核心立场/性格不变量
    立誓(人物, &'static str, &'static str),
    /// 人物后文实际践行某立场（若与立誓不符，状态机自动报冲突）
    践行(人物, &'static str, &'static str),
    /// 记录客观时间/生辰/年龄锚点
    记时(人物, &'static str, &'static str),
    /// 后文核对时间/生辰/年龄锚点（若与前文锚点矛盾，状态机自动报冲突）
    核时(人物, &'static str, &'static str),
    /// 记录贾府整体世运变化
    世运(世运态),
    /// 第 1/5 回注册判词契约（合卷时由机器自动比对终态，无需手工写违谶）
    设谶(判词, &'static str),
    /// 埋下因果伏笔
    起因(&'static str),
    /// 推进已有因果伏笔（校验该因果已在账中）
    推进(&'static str, &'static str),
    /// 销账已埋下的因果伏笔
    了结(&'static str, &'static str),
}

impl 事件 {
    /// 返回事件涉及的所有人物（去重由调用方按需处理）
    pub fn 涉及人物(self) -> Vec<人物> {
        use 事件::*;
        match self {
            在场(p, _)
            | 入住(p, _)
            | 得物(_, p)
            | 遗失(_, p)
            | 寻回(_, p)
            | 动用(_, p)
            | 焚毁(_, p)
            | 转身(p, _, _)
            | 离世(p, _)
            | 落泪(p, _)
            | 立誓(p, _, _)
            | 践行(p, _, _)
            | 记时(p, _, _)
            | 核时(p, _, _) => vec![p],
            移交(_, from, to) => {
                if from == to {
                    vec![from]
                } else {
                    vec![from, to]
                }
            }
            世运(_) | 设谶(_, _) | 起因(_) | 推进(_, _) | 了结(_, _) => Vec::new(),
        }
    }

    pub fn 涉及信物(self) -> Option<信物> {
        use 事件::*;
        match self {
            得物(i, _)
            | 移交(i, _, _)
            | 遗失(i, _)
            | 寻回(i, _)
            | 动用(i, _)
            | 焚毁(i, _) => Some(i),
            _ => None,
        }
    }

    pub fn 涉及居所(self) -> Option<居所> {
        match self {
            事件::在场(_, place) | 事件::入住(_, place) => Some(place),
            _ => None,
        }
    }

    pub fn 涉及因果(self) -> Option<&'static str> {
        match self {
            事件::起因(name) | 事件::推进(name, _) | 事件::了结(name, _) => Some(name),
            _ => None,
        }
    }

    pub fn 涉及判词(self) -> Option<判词> {
        match self {
            事件::设谶(p, _) => Some(p),
            _ => None,
        }
    }
}

pub struct 幕次 {
    pub 标题: &'static str,
    pub 事件列: &'static [事件],
    pub 源码列: &'static [&'static str],
    pub 正文: &'static str,
}

pub struct 回目 {
    pub 回次: u32,
    pub 标题: &'static str,
    pub 幕列: &'static [幕次],
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum 物态 {
    持有(人物),
    失落,
    已焚毁,
}

impl fmt::Display for 物态 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            物态::持有(p) => write!(f, "持有（{}）", p),
            物态::失落 => f.write_str("失落"),
            物态::已焚毁 => f.write_str("已焚毁"),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct 冲突记录 {
    pub 回次: u32,
    pub 幕号: usize,
    pub 指令号: usize,
    pub 源码: String,
    pub 类别: &'static str,
    pub 原因: String,
}

impl fmt::Display for 冲突记录 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "第{}回·第{}幕·指令#{} [{}] ({}): {}",
            self.回次, self.幕号, self.指令号, self.类别, self.源码, self.原因
        )
    }
}

#[derive(Debug, Clone)]
pub struct 判词核验项 {
    pub 判词: 判词,
    pub 设谶回: u32,
    pub 契约原文: &'static str,
    pub 通过: bool,
    pub 机器判定说明: String,
}

#[derive(Debug, Clone)]
pub struct 流转记录 {
    pub 回次: u32,
    pub 信物: 信物,
    pub 说明: String,
}

#[derive(Debug, Clone)]
pub struct 因果记录 {
    pub 名称: &'static str,
    pub 起因回: u32,
    pub 推进次数: usize,
    pub 了结回: Option<u32>,
    pub 结语: Option<&'static str>,
}

#[derive(Debug, Clone)]
pub struct 红楼状态 {
    pub 信物账: BTreeMap<信物, 物态>,
    pub 居所账: BTreeMap<人物, 居所>,
    pub 人物状态: BTreeMap<人物, 状态>,
    pub 历史状态: BTreeMap<人物, BTreeSet<状态>>,
    pub 死因账: BTreeMap<人物, (u32, &'static str)>,
    pub 立场账: BTreeMap<(人物, &'static str), (u32, &'static str)>,
    pub 时间账: BTreeMap<(人物, &'static str), (u32, &'static str)>,
    pub 设谶账: BTreeMap<判词, (u32, &'static str)>,
    pub 因果账: BTreeMap<&'static str, 因果记录>,
    pub 流转日志: Vec<流转记录>,
    pub 当前世运: 世运态,
    pub 泪债余额: u32,
}

impl Default for 红楼状态 {
    fn default() -> Self {
        Self::新建()
    }
}

impl 红楼状态 {
    pub fn 新建() -> Self {
        Self {
            信物账: BTreeMap::new(),
            居所账: BTreeMap::new(),
            人物状态: BTreeMap::new(),
            历史状态: BTreeMap::new(),
            死因账: BTreeMap::new(),
            立场账: BTreeMap::new(),
            时间账: BTreeMap::new(),
            设谶账: BTreeMap::new(),
            因果账: BTreeMap::new(),
            流转日志: Vec::new(),
            当前世运: 世运态::鼎盛,
            泪债余额: 4,
        }
    }

    fn 查在世(&self, p: 人物) -> Result<(), (&'static str, String)> {
        if self.人物状态.get(&p) == Some(&状态::离世) {
            return Err(("状态机非法迁移", format!("{}已离世，不得再入局活动", p)));
        }
        Ok(())
    }

    fn 记状态(&mut self, p: 人物, st: 状态) {
        self.人物状态.insert(p, st);
        self.历史状态.entry(p).or_default().insert(st);
    }

    pub fn 执行(&mut self, 回次: u32, ev: 事件) -> Result<(), (&'static str, String)> {
        use 事件::*;
        match ev {
            在场(p, place) => {
                self.查在世(p)?;
                self.居所账.entry(p).or_insert(place);
            }
            入住(p, place) => {
                self.查在世(p)?;
                self.居所账.insert(p, place);
            }
            得物(item, owner) => {
                self.查在世(owner)?;
                if let Some(st) = self.信物账.get(&item) {
                    return Err((
                        "信物所有权冲突",
                        format!("「{}」已在册（{}），不可重复登记", item, st),
                    ));
                }
                self.信物账.insert(item, 物态::持有(owner));
                self.流转日志.push(流转记录 {
                    回次,
                    信物: item,
                    说明: format!("首次登记归 {}", owner),
                });
            }
            移交(item, from, to) => {
                self.查在世(from)?;
                self.查在世(to)?;
                match self.信物账.get(&item) {
                    Some(物态::持有(cur)) if *cur == from => {
                        self.信物账.insert(item, 物态::持有(to));
                        self.流转日志.push(流转记录 {
                            回次,
                            信物: item,
                            说明: format!("{} -> {}", from, to),
                        });
                    }
                    Some(物态::持有(cur)) => {
                        return Err((
                            "信物所有权冲突",
                            format!("「{}」现归{}所有，{}无权移交", item, cur, from),
                        ));
                    }
                    other => {
                        return Err((
                            "信物所有权冲突",
                            format!("「{}」当前状态为 {:?}，{}无法移交", item, other, from),
                        ));
                    }
                }
            }
            遗失(item, owner) => {
                self.查在世(owner)?;
                match self.信物账.get(&item) {
                    Some(物态::持有(cur)) if *cur == owner => {
                        self.信物账.insert(item, 物态::失落);
                        self.流转日志.push(流转记录 {
                            回次,
                            信物: item,
                            说明: format!("{} 遗失", owner),
                        });
                    }
                    other => {
                        return Err((
                            "信物所有权冲突",
                            format!("{}未持有「{}」（{:?}），何来遗失", owner, item, other),
                        ));
                    }
                }
            }
            寻回(item, finder) => {
                self.查在世(finder)?;
                match self.信物账.get(&item) {
                    Some(物态::失落) => {
                        self.信物账.insert(item, 物态::持有(finder));
                        self.流转日志.push(流转记录 {
                            回次,
                            信物: item,
                            说明: format!("{} 寻回", finder),
                        });
                    }
                    other => {
                        return Err((
                            "信物所有权冲突",
                            format!("「{}」并未失落（{:?}），无须寻回", item, other),
                        ));
                    }
                }
            }
            动用(item, user) => {
                self.查在世(user)?;
                match self.信物账.get(&item) {
                    Some(物态::持有(cur)) if *cur == user => {}
                    Some(物态::持有(cur)) => {
                        return Err((
                            "信物所有权冲突",
                            format!("「{}」现归{}持有，{}无权动用", item, cur, user),
                        ));
                    }
                    other => {
                        return Err((
                            "信物所有权冲突",
                            format!("「{}」当前状态为 {:?}，{}无法动用", item, other, user),
                        ));
                    }
                }
            }
            焚毁(item, actor) => {
                self.查在世(actor)?;
                match self.信物账.get(&item) {
                    Some(物态::持有(cur)) if *cur == actor => {
                        self.信物账.insert(item, 物态::已焚毁);
                        self.流转日志.push(流转记录 {
                            回次,
                            信物: item,
                            说明: format!("{} 焚毁", actor),
                        });
                    }
                    Some(物态::持有(cur)) => {
                        return Err((
                            "信物所有权冲突",
                            format!("「{}」不在{}手中（现归{}），无法焚毁", item, actor, cur),
                        ));
                    }
                    other => {
                        return Err((
                            "信物所有权冲突",
                            format!("「{}」状态为 {:?}，{}无法焚毁", item, other, actor),
                        ));
                    }
                }
            }
            转身(p, expected_from, to) => {
                self.查在世(p)?;
                let cur = *self.人物状态.get(&p).unwrap_or(&状态::在世);
                if cur != expected_from {
                    return Err((
                        "状态机非法迁移",
                        format!("{}当前状态为{}，并非{}", p, cur, expected_from),
                    ));
                }
                self.记状态(p, to);
            }
            离世(p, cause) => {
                self.查在世(p)?;
                self.记状态(p, 状态::离世);
                self.死因账.insert(p, (回次, cause));
            }
            落泪(p, drops) => {
                self.查在世(p)?;
                if p == 人物::黛玉 {
                    if self.泪债余额 < drops {
                        return Err((
                            "泪债守恒冲突",
                            format!("黛玉泪债仅余{}份，却欲还{}份", self.泪债余额, drops),
                        ));
                    }
                    self.泪债余额 -= drops;
                }
            }
            立誓(p, key, val) => {
                self.查在世(p)?;
                self.立场账.insert((p, key), (回次, val));
            }
            践行(p, key, actual) => {
                self.查在世(p)?;
                if let Some((orig_ch, expected)) = self.立场账.get(&(p, key)) {
                    if *expected != actual {
                        return Err((
                            "人物立场不变量冲突",
                            format!(
                                "{}在「{}」上违背第{}回立誓：前文为「{}」，本回实为「{}」",
                                p, key, orig_ch, expected, actual
                            ),
                        ));
                    }
                }
            }
            记时(p, key, val) => {
                self.时间账.insert((p, key), (回次, val));
            }
            核时(p, key, actual) => {
                if let Some((orig_ch, expected)) = self.时间账.get(&(p, key)) {
                    if *expected != actual {
                        return Err((
                            "时间/年岁锚点冲突",
                            format!(
                                "{}「{}」与第{}回原文锚点矛盾：前文为「{}」，本回记为「{}」",
                                p, key, orig_ch, expected, actual
                            ),
                        ));
                    }
                }
            }
            世运(s) => {
                self.当前世运 = s;
            }
            设谶(p, contract) => {
                self.设谶账.insert(p, (回次, contract));
            }
            起因(name) => {
                if self.因果账.contains_key(name) {
                    return Err((
                        "因果账本冲突",
                        format!("因果「{}」已在账中，不可重复起头", name),
                    ));
                }
                self.因果账.insert(
                    name,
                    因果记录 {
                        名称: name,
                        起因回: 回次,
                        推进次数: 0,
                        了结回: None,
                        结语: None,
                    },
                );
            }
            推进(name, _) => match self.因果账.get_mut(name) {
                Some(rec) if rec.了结回.is_none() => {
                    rec.推进次数 += 1;
                }
                Some(rec) => {
                    return Err((
                        "因果账本冲突",
                        format!("因果「{}」已于第{}回了结，不得再推进", name, rec.了结回.unwrap()),
                    ));
                }
                None => {
                    return Err((
                        "因果账本冲突",
                        format!("因果「{}」尚未埋设即推进", name),
                    ));
                }
            },
            了结(name, closing) => match self.因果账.get_mut(name) {
                Some(rec) if rec.了结回.is_none() => {
                    if name == "木石前盟·还泪之债" && self.泪债余额 > 0 {
                        return Err((
                            "泪债守恒冲突",
                            format!("「{}」尚余{}份泪债未还，不得提前销账", name, self.泪债余额),
                        ));
                    }
                    rec.了结回 = Some(回次);
                    rec.结语 = Some(closing);
                }
                Some(rec) => {
                    return Err((
                        "因果账本冲突",
                        format!("因果「{}」已于第{}回了结，不可重复销账", name, rec.了结回.unwrap()),
                    ));
                }
                None => {
                    return Err((
                        "因果账本冲突",
                        format!("因果「{}」无因而结（前文未埋设）", name),
                    ));
                }
            },
        }
        Ok(())
    }

    /// 合卷时由状态机自动比对第 1/5 回设下的所有判词契约与第 120 回实际终态
    pub fn 核验全部判词(&self) -> Vec<判词核验项> {
        let mut out = Vec::new();
        for (&p, &(设回, 契约)) in &self.设谶账 {
            let (ok, msg) = match p {
                判词::总纲_白茫茫大地真干净 => {
                    if self.当前世运 == 世运态::彻底败亡 {
                        (true, "终局世运为彻底败亡，与“白茫茫大地真干净”一致".to_string())
                    } else {
                        (
                            false,
                            format!(
                                "终局世运实为 {}，与“食尽鸟投林、白茫茫大地真干净”相悖",
                                self.当前世运
                            ),
                        )
                    }
                }
                判词::黛玉_玉带林中挂 => {
                    let dead = self.人物状态.get(&人物::黛玉) == Some(&状态::离世);
                    if dead && self.泪债余额 == 0 {
                        (true, "黛玉泪债归零且离世，木石前盟化虚话".to_string())
                    } else {
                        (
                            false,
                            format!(
                                "黛玉终态 {:?}、泪债余额 {}，未完成泪尽而逝",
                                self.人物状态.get(&人物::黛玉),
                                self.泪债余额
                            ),
                        )
                    }
                }
                判词::宝钗_金簪雪里埋 => {
                    let married = self
                        .历史状态
                        .get(&人物::宝钗)
                        .map(|s| s.contains(&状态::出嫁))
                        .unwrap_or(false);
                    let baoyu_monk = self.人物状态.get(&人物::宝玉) == Some(&状态::出家);
                    if married && baoyu_monk {
                        (true, "宝钗成婚而宝玉终究出家，独守空闺".to_string())
                    } else {
                        (false, "宝钗婚配与宝玉出家条件未同时满足".to_string())
                    }
                }
                判词::元春_虎兕相逢大梦归 => match self.死因账.get(&人物::元春) {
                    Some((ch, cause)) if cause.contains("宫变") || cause.contains("政变") => {
                        (true, format!("第{}回元春因「{}」薨逝，吻合虎兕相逢", ch, cause))
                    }
                    Some((ch, cause)) => (
                        false,
                        format!(
                            "第{}回元春死因为「{}」，非“虎兕相逢”之变，且与存年43岁年龄线冲突",
                            ch, cause
                        ),
                    ),
                    None => (false, "元春终局未见薨逝记录".to_string()),
                },
                判词::探春_千里东风一梦遥 => {
                    let far = self.人物状态.get(&人物::探春) == Some(&状态::远嫁)
                        && self.居所账.get(&人物::探春) == Some(&居所::海疆);
                    if far {
                        (true, "探春远嫁海疆，骨肉分离".to_string())
                    } else {
                        (false, "探春未进入远嫁海疆终态".to_string())
                    }
                }
                判词::湘云_厮配得才貌仙郎 => {
                    let kirin_closed = self
                        .因果账
                        .get("张道士金麒麟与卫若兰伏笔")
                        .and_then(|r| r.了结回)
                        .is_some();
                    if kirin_closed {
                        (true, "湘云与卫若兰金麒麟伏笔完整收束".to_string())
                    } else {
                        (
                            false,
                            "「张道士金麒麟与卫若兰伏笔」合卷仍未了结，卫若兰后40回缺席"
                                .to_string(),
                        )
                    }
                }
                判词::妙玉_终陷淖泥中 => {
                    let st = self.人物状态.get(&人物::妙玉);
                    if st == Some(&状态::失踪) {
                        (
                            false,
                            "妙玉终态仅为「失踪（不知下落）」，回避了“终陷淖泥中”的明确结算"
                                .to_string(),
                        )
                    } else if st == Some(&状态::离世) {
                        (true, "妙玉终陷淖泥并离世，完成判词结算".to_string())
                    } else {
                        (
                            false,
                            format!("妙玉终态为 {:?}，未完成“终陷淖泥中”命运结算", st),
                        )
                    }
                }
                判词::迎春_一载赴黄粱 => {
                    let dead = self.人物状态.get(&人物::迎春) == Some(&状态::离世);
                    if dead {
                        (true, "迎春误嫁孙绍祖后受虐离世".to_string())
                    } else {
                        (false, "迎春未完成受虐离世终态".to_string())
                    }
                }
                判词::惜春_独卧青灯古佛旁 => {
                    if self.人物状态.get(&人物::惜春) == Some(&状态::出家) {
                        (true, "惜春勘破三春、出家修行".to_string())
                    } else {
                        (false, "惜春未进入出家终态".to_string())
                    }
                }
                判词::熙凤_一从二令三人木 => {
                    let divorced = self
                        .历史状态
                        .get(&人物::王熙凤)
                        .map(|s| s.contains(&状态::休弃))
                        .unwrap_or(false);
                    let at_jinling = self.居所账.get(&人物::王熙凤) == Some(&居所::金陵);
                    if divorced && at_jinling {
                        (true, "凤姐被休弃并哭向金陵".to_string())
                    } else {
                        (
                            false,
                            format!(
                                "凤姐终局居所为 {:?}、历史状态 {:?}，缺失「休弃（人木）」与「归金陵」节点",
                                self.居所账.get(&人物::王熙凤),
                                self.历史状态.get(&人物::王熙凤)
                            ),
                        )
                    }
                }
                判词::巧姐_偶因济刘氏 => {
                    let saved = self
                        .因果账
                        .get("刘姥姥济困伏巧姐恩缘")
                        .and_then(|r| r.了结回)
                        .is_some();
                    if saved {
                        (true, "巧姐危难时得刘姥姥救往乡间".to_string())
                    } else {
                        (false, "巧姐未获刘姥姥救济".to_string())
                    }
                }
                判词::李纨_桃李春风结子完 => {
                    let closed = self
                        .因果账
                        .get("李纨课子贾兰")
                        .and_then(|r| r.了结回)
                        .is_some();
                    if closed {
                        (true, "贾兰中举，李纨晚年得荣".to_string())
                    } else {
                        (false, "李纨课子贾兰支线未收束".to_string())
                    }
                }
                判词::可卿_情天情海幻情身 => {
                    if self.人物状态.get(&人物::秦可卿) == Some(&状态::离世) {
                        (true, "秦可卿第13回早逝于宁国府".to_string())
                    } else {
                        (false, "秦可卿未离世".to_string())
                    }
                }
            };
            out.push(判词核验项 {
                判词: p,
                设谶回: 设回,
                契约原文: 契约,
                通过: ok,
                机器判定说明: msg,
            });
        }
        out
    }

    pub fn 未了因果列表(&self) -> Vec<&因果记录> {
        self.因果账.values().filter(|r| r.了结回.is_none()).collect()
    }

    pub fn 已结因果列表(&self) -> Vec<&因果记录> {
        self.因果账.values().filter(|r| r.了结回.is_some()).collect()
    }
}
