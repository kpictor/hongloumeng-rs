use hongloumeng_rs::{
    判词, 审计模式, 生成离线阅读器, 程高百二十回, 试演单步, 运行审计,
};

#[test]
fn test_all_120_chapters_non_empty() {
    let mut total_chapters = 0usize;
    let mut total_events = 0usize;
    for vol in 程高百二十回 {
        for ch in *vol {
            total_chapters += 1;
            let ch_evs: usize = ch.幕列.iter().map(|s| s.事件列.len()).sum();
            assert!(ch_evs > 0, "第{}回不能是空回", ch.回次);
            total_events += ch_evs;
        }
    }
    assert_eq!(total_chapters, 120);
    assert!(total_events >= 200);
}

#[test]
fn test_front80_zero_runtime_conflicts_and_back40_auto_detected() {
    let report = 运行审计(程高百二十回, 审计模式::CollectChengGao, None);
    assert!(!report.是否严丝合缝);
    // 前 80 回内部 0 冲突，所有运行期自动捕获的冲突全部出现在后 40 回
    assert!(
        report.运行期冲突.iter().all(|c| c.回次 >= 81),
        "前80回不应出现运行期冲突：{:?}",
        report.运行期冲突
    );
    assert_eq!(
        report.运行期冲突.len(),
        3,
        "应自动捕获第85回生辰、第95回元春年岁、第119回宝玉科举共3处运行期客观冲突：{:?}",
        report.运行期冲突
    );
    let panci_fail = report.判词核验.iter().filter(|p| !p.通过).count();
    assert_eq!(panci_fail, 5, "合卷应自动核验出 5 条第 5 回判词违背");
    assert!(report.终态.未了因果列表().len() >= 6, "合卷应自动检出多条前80回断头悬案");
    assert_eq!(report.终态.泪债余额, 0, "黛玉泪债合卷应归零");
}

#[test]
fn test_rehearse_omit_old_handkerchief_breaks_ch97() {
    let report = 运行审计(程高百二十回, 审计模式::CollectChengGao, Some((34, 1, 2)));
    assert!(
        report
            .运行期冲突
            .iter()
            .any(|c| c.回次 == 97 && c.类别 == "信物所有权冲突"),
        "删去第34回赠旧帕后，第97回焚毁旧帕必须触发信物所有权冲突"
    );
}

#[test]
fn test_rehearse_omit_daiyu_tear_breaks_ch98() {
    let report = 运行审计(程高百二十回, 审计模式::CollectChengGao, Some((3, 1, 5)));
    assert!(
        report
            .运行期冲突
            .iter()
            .any(|c| c.回次 == 98 && c.类别 == "泪债守恒冲突"),
        "删去第3回黛玉初见落泪后，第98回了结还泪之债必须触发泪债守恒冲突"
    );
}

#[test]
fn test_offline_html_generation() {
    let html = 生成离线阅读器(程高百二十回);
    assert!(html.contains("<!DOCTYPE html>"));
    assert!(html.contains("第120回"));
    assert!(html.contains("反事实推演"));
}

#[test]
fn test_no_placeholder_chapters_or_malformed_titles() {
    let mut total_events = 0usize;
    for vol in 程高百二十回 {
        for ch in *vol {
            assert!(!ch.标题.contains("姽 词"), "第{}回标题存在错漏空格：{}", ch.回次, ch.标题);
            assert!(!ch.标题.contains("  "), "第{}回标题存在双空格：{}", ch.回次, ch.标题);
            for scene in ch.幕列 {
                total_events += scene.事件列.len();
                let prose = scene.正文.trim();
                assert!(!prose.is_empty(), "第{}回正文不能为空", ch.回次);
                assert!(!prose.ends_with("……"), "第{}回正文仍为截断占位：{}", ch.回次, prose);
                assert!(
                    !prose.starts_with("话说")
                        && !prose.starts_with("却说")
                        && !prose.starts_with("且说"),
                    "第{}回正文仍为原文摘录占位：{}",
                    ch.回次,
                    prose
                );
            }
        }
    }
    assert!(
        total_events >= 280,
        "全书重写后客观事件总数应 >= 280，当前为 {}",
        total_events
    );
}

#[test]
fn test_extended_counterfactual_rehearsals() {
    let baseline = 运行审计(程高百二十回, 审计模式::CollectChengGao, None);

    // 删去第94回失通灵玉 -> 第116回寻回冲突
    let d94 = 试演单步(程高百二十回, &baseline, (94, 1, 2));
    assert!(
        d94.新增冲突
            .iter()
            .any(|c| c.回次 == 116 && c.类别 == "信物所有权冲突"),
        "94.1.2 diff: {:?}",
        d94.新增冲突
    );

    // 删去第66回赠鸳鸯剑 -> 第66回动用冲突
    let d66 = 试演单步(程高百二十回, &baseline, (66, 1, 2));
    assert!(
        d66.新增冲突
            .iter()
            .any(|c| c.回次 == 66 && c.类别 == "信物所有权冲突"),
        "66.1.2 diff: {:?}",
        d66.新增冲突
    );

    // 删去第2回宝玉立誓 -> 消除第119回立场冲突
    let d2 = 试演单步(程高百二十回, &baseline, (2, 1, 3));
    assert!(
        d2.消除冲突
            .iter()
            .any(|c| c.回次 == 119 && c.类别 == "人物立场不变量冲突"),
        "2.1.3 diff: {:?}",
        d2.消除冲突
    );

    // 删去第62回黛玉生辰锚点 -> 消除第85回时间锚点冲突
    let d62 = 试演单步(程高百二十回, &baseline, (62, 1, 2));
    assert!(
        d62.消除冲突
            .iter()
            .any(|c| c.回次 == 85 && c.类别 == "时间/年岁锚点冲突"),
        "62.1.2 diff: {:?}",
        d62.消除冲突
    );

    // 删去第112回妙玉失踪 -> 判词核验仍不应通过
    let r112 = 运行审计(程高百二十回, 审计模式::CollectChengGao, Some((112, 1, 1)));
    let miaoyu = r112
        .判词核验
        .iter()
        .find(|p| p.判词 == 判词::妙玉_终陷淖泥中)
        .expect("应含妙玉判词");
    assert!(!miaoyu.通过, "删去妙玉失踪后，妙玉判词仍应判定未完成结算");
}
