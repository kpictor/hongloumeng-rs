use hongloumeng_rs::{运行审计, 生成离线阅读器, 审计模式, 程高百二十回};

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
    assert_eq!(report.运行期冲突.len(), 3, "应自动捕获第85回生辰、第95回元春年岁、第119回宝玉科举共3处运行期客观冲突");
    let panci_fail = report.判词核验.iter().filter(|p| !p.通过).count();
    assert_eq!(panci_fail, 5, "合卷应自动核验出 5 条第 5 回判词违背");
    assert!(report.终态.未了因果列表().len() >= 6, "合卷应自动检出多条前80回断头悬案");
}

#[test]
fn test_rehearse_omit_old_handkerchief_breaks_ch97() {
    let report = 运行审计(程高百二十回, 审计模式::CollectChengGao, Some((34, 1, 2)));
    assert!(
        report.运行期冲突.iter().any(|c| c.回次 == 97 && c.类别 == "信物所有权冲突"),
        "删去第34回赠旧帕后，第97回焚毁旧帕必须触发信物所有权冲突"
    );
}

#[test]
fn test_rehearse_omit_daiyu_tear_breaks_ch98() {
    let report = 运行审计(程高百二十回, 审计模式::CollectChengGao, Some((3, 1, 5)));
    assert!(
        report.运行期冲突.iter().any(|c| c.回次 == 98 && c.类别 == "泪债守恒冲突"),
        "删去第3回黛玉初见落泪后，第98回了结还泪之债必须触发泪债守恒冲突"
    );
}

#[test]
fn test_offline_html_generation() {
    let html = 生成离线阅读器(程高百二十回);
    assert!(html.contains("<!DOCTYPE html>"));
    assert!(html.contains("第120回"));
    assert!(html.contains("反事实试演"));
}
