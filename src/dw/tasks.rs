//! 任务登记与分发
//!
//! 通过 `tasks!` 宏从任务名列表统一生成
//! [`Task`] 枚举、全部任务列表与 [`run_task`] 分发函数

#[path = "tasks/万圣节.rs"]
mod 万圣节;
#[path = "tasks/世界树.rs"]
mod 世界树;
#[path = "tasks/中秋礼盒.rs"]
mod 中秋礼盒;
#[path = "tasks/乐斗.rs"]
mod 乐斗;
#[path = "tasks/乐斗游记.rs"]
mod 乐斗游记;
#[path = "tasks/乐斗能量.rs"]
mod 乐斗能量;
#[path = "tasks/乐斗菜单.rs"]
mod 乐斗菜单;
#[path = "tasks/乐斗驿站.rs"]
mod 乐斗驿站;
#[path = "tasks/乐斗黄历.rs"]
mod 乐斗黄历;
#[path = "tasks/今日活跃度.rs"]
mod 今日活跃度;
#[path = "tasks/仙武修真.rs"]
mod 仙武修真;
#[path = "tasks/任务.rs"]
mod 任务;
#[path = "tasks/任务派遣中心.rs"]
mod 任务派遣中心;
#[path = "tasks/会武.rs"]
mod 会武;
#[path = "tasks/侠侣.rs"]
mod 侠侣;
#[path = "tasks/侠士客栈.rs"]
mod 侠士客栈;
#[path = "tasks/侠客岛.rs"]
mod 侠客岛;
#[path = "tasks/元武登高.rs"]
mod 元武登高;
#[path = "tasks/兑换码.rs"]
mod 兑换码;
#[path = "tasks/全民乱斗.rs"]
mod 全民乱斗;
#[path = "tasks/冬季回馈.rs"]
mod 冬季回馈;
#[path = "tasks/分享.rs"]
mod 分享;
#[path = "tasks/刮刮卡.rs"]
mod 刮刮卡;
#[path = "tasks/十二宫.rs"]
mod 十二宫;
#[path = "tasks/华山论剑.rs"]
mod 华山论剑;
#[path = "tasks/历练.rs"]
mod 历练;
#[path = "tasks/双节签到.rs"]
mod 双节签到;
#[path = "tasks/吉利兑.rs"]
mod 吉利兑;
#[path = "tasks/周周礼包.rs"]
mod 周周礼包;
#[path = "tasks/器魂附魔.rs"]
mod 器魂附魔;
#[path = "tasks/圣诞有礼.rs"]
mod 圣诞有礼;
#[path = "tasks/大侠回归.rs"]
mod 大侠回归;
#[path = "tasks/好礼提升.rs"]
mod 好礼提升;
#[path = "tasks/娃娃机.rs"]
mod 娃娃机;
#[path = "tasks/巅峰之战.rs"]
mod 巅峰之战;
#[path = "tasks/帮派商会.rs"]
mod 帮派商会;
#[path = "tasks/帮派祭坛.rs"]
mod 帮派祭坛;
#[path = "tasks/帮派远征军.rs"]
mod 帮派远征军;
#[path = "tasks/帮派黄金联赛.rs"]
mod 帮派黄金联赛;
#[path = "tasks/幸运转盘.rs"]
mod 幸运转盘;
#[path = "tasks/幸运金蛋.rs"]
mod 幸运金蛋;
#[path = "tasks/幻境.rs"]
mod 幻境;
#[path = "tasks/开学季.rs"]
mod 开学季;
#[path = "tasks/徽章战令.rs"]
mod 徽章战令;
#[path = "tasks/我的帮派.rs"]
mod 我的帮派;
#[path = "tasks/抢地盘.rs"]
mod 抢地盘;
#[path = "tasks/挑战领奖.rs"]
mod 挑战领奖;
#[path = "tasks/掠夺.rs"]
mod 掠夺;
#[path = "tasks/斗境探秘.rs"]
mod 斗境探秘;
#[path = "tasks/新春礼包.rs"]
mod 新春礼包;
#[path = "tasks/时空遗迹.rs"]
mod 时空遗迹;
#[path = "tasks/梦想之旅.rs"]
mod 梦想之旅;
#[path = "tasks/武林.rs"]
mod 武林;
#[path = "tasks/武林盟主.rs"]
mod 武林盟主;
#[path = "tasks/每日奖励.rs"]
mod 每日奖励;
#[path = "tasks/每日宝箱.rs"]
mod 每日宝箱;
#[path = "tasks/江湖长梦.rs"]
mod 江湖长梦;
#[path = "tasks/活跃礼包.rs"]
mod 活跃礼包;
#[path = "tasks/浩劫宝箱.rs"]
mod 浩劫宝箱;
#[path = "tasks/深渊之潮.rs"]
mod 深渊之潮;
#[path = "tasks/深渊秘宝.rs"]
mod 深渊秘宝;
#[path = "tasks/激运牌.rs"]
mod 激运牌;
#[path = "tasks/猜单双.rs"]
mod 猜单双;
#[path = "tasks/画卷迷踪.rs"]
mod 画卷迷踪;
#[path = "tasks/登录商店.rs"]
mod 登录商店;
#[path = "tasks/登录有礼.rs"]
mod 登录有礼;
#[path = "tasks/矿洞.rs"]
mod 矿洞;
#[path = "tasks/神魔转盘.rs"]
mod 神魔转盘;
#[path = "tasks/秘籍封印.rs"]
mod 秘籍封印;
#[path = "tasks/竞技场.rs"]
mod 竞技场;
#[path = "tasks/结拜.rs"]
mod 结拜;
#[path = "tasks/群侠.rs"]
mod 群侠;
#[path = "tasks/群雄逐鹿.rs"]
mod 群雄逐鹿;
#[path = "tasks/职业挑战.rs"]
mod 职业挑战;
#[path = "tasks/背包.rs"]
mod 背包;
#[path = "tasks/许愿.rs"]
mod 许愿;
#[path = "tasks/豪侠出世.rs"]
mod 豪侠出世;
#[path = "tasks/踢馆.rs"]
mod 踢馆;
#[path = "tasks/邪神秘宝.rs"]
mod 邪神秘宝;
#[path = "tasks/重阳太白诗会.rs"]
mod 重阳太白诗会;
#[path = "tasks/金秋回馈.rs"]
mod 金秋回馈;
#[path = "tasks/镖行天下.rs"]
mod 镖行天下;
#[path = "tasks/门派.rs"]
mod 门派;
#[path = "tasks/门派邀请赛.rs"]
mod 门派邀请赛;
#[path = "tasks/问鼎天下.rs"]
mod 问鼎天下;
#[path = "tasks/领取徒弟经验.rs"]
mod 领取徒弟经验;
#[path = "tasks/飞升大作战.rs"]
mod 飞升大作战;
#[path = "tasks/龙凰之境.rs"]
mod 龙凰之境;

use crate::dw::daledou::DaLeDou;

/// 从任务名列表生成任务枚举、全部任务列表和分发函数
///
/// 新增任务需在上方登记 `#[path = "tasks/<任务名>.rs"] mod <任务名>;`，
/// 并在 `tasks!` 调用中加一行任务名，枚举变体、`all()` 列表、
/// `run_task` 分发自动同步
macro_rules! tasks {
    ($($任务:ident),* $(,)?) => {
        /// 玩法任务枚举，变体由 tasks! 宏统一登记
        #[derive(Clone, Debug)]
        pub enum Task {
            $($任务),*
        }

        impl Task {
            /// 返回全部任务列表（内部使用）
            pub fn all() -> &'static [Task] {
                &[$(Task::$任务),*]
            }
        }

        /// 运行单个任务
        pub async fn run_task(d: &DaLeDou, name: &Task) {
            match name {
                $(Task::$任务 => $任务::run(d).await),*
            }
        }
    };
}

tasks! {
    分享,
    乐斗,
    武林,
    结拜,
    侠侣,
    群侠,
    矿洞,
    掠夺,
    踢馆,
    许愿,
    历练,
    幻境,
    门派,
    会武,
    背包,
    竞技场,
    十二宫,
    抢地盘,
    侠客岛,
    世界树,
    每日奖励,
    每日宝箱,
    邪神秘宝,
    华山论剑,
    巅峰之战,
    镖行天下,
    群雄逐鹿,
    画卷迷踪,
    任务,
    帮派祭坛,
    梦想之旅,
    问鼎天下,
    帮派商会,
    武林盟主,
    全民乱斗,
    侠士客栈,
    江湖长梦,
    深渊之潮,
    时空遗迹,
    龙凰之境,
    我的帮派,
    门派邀请赛,
    帮派远征军,
    飞升大作战,
    今日活跃度,
    帮派黄金联赛,
    任务派遣中心,
    领取徒弟经验,
    仙武修真,
    乐斗黄历,
    器魂附魔,
    兑换码,
    激运牌,
    猜单双,
    娃娃机,
    开学季,
    刮刮卡,
    吉利兑,
    万圣节,
    乐斗驿站,
    神魔转盘,
    登录有礼,
    徽章战令,
    职业挑战,
    挑战领奖,
    斗境探秘,
    深渊秘宝,
    活跃礼包,
    乐斗游记,
    浩劫宝箱,
    周周礼包,
    好礼提升,
    幸运金蛋,
    元武登高,
    乐斗菜单,
    幸运转盘,
    金秋回馈,
    冬季回馈,
    大侠回归,
    登录商店,
    豪侠出世,
    秘籍封印,
    中秋礼盒,
    乐斗能量,
    双节签到,
    新春礼包,
    圣诞有礼,
    重阳太白诗会,
}

#[cfg(test)]
mod tests {
    use super::*;

    // 任务列表数量：锁定登记完整性，防止重构时漏任务
    #[test]
    fn test_task_all_count() {
        assert_eq!(Task::all().len(), 88);
    }

    // 任务列表不允许重复
    #[test]
    fn test_task_all_no_duplicates() {
        let mut seen = std::collections::HashSet::new();
        for task in Task::all() {
            assert!(seen.insert(format!("{task:?}")), "任务重复登记：{task:?}");
        }
    }

    // 解析 mod 声明并校验 `#[path = "..."]` 文件名与模块名一致，返回模块名集合
    fn parse_mod_declarations(
        src: &str,
        dir: &str,
    ) -> Result<std::collections::BTreeSet<String>, String> {
        let lines: Vec<&str> = src.lines().collect();
        let mut declared = std::collections::BTreeSet::new();
        let attr_prefix = format!("#[path = \"{dir}");
        for (i, line) in lines.iter().enumerate() {
            let Some(module) = line.strip_prefix("mod ").and_then(|s| s.strip_suffix(';')) else {
                continue;
            };
            let prev = if i == 0 { "" } else { lines[i - 1] };
            if let Some(rest) = prev.strip_prefix(&attr_prefix) {
                let file = rest.strip_suffix("\"]").unwrap();
                let stem = file.strip_suffix(".rs").unwrap();
                if stem != module {
                    return Err(format!("#[path] 文件名与模块名不一致：{file}"));
                }
            }
            declared.insert(module.to_string());
        }
        Ok(declared)
    }

    // mod 声明、目录文件与 tasks! 列表保持一致
    #[test]
    fn test_task_mods_consistent() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
        let src = std::fs::read_to_string(root.join("src/dw/tasks.rs")).unwrap();
        let declared = parse_mod_declarations(&src, "tasks/").unwrap();
        let mut files = std::collections::BTreeSet::new();
        for entry in std::fs::read_dir(root.join("src/dw/tasks")).unwrap() {
            let name = entry.unwrap().file_name().into_string().unwrap();
            if let Some(stem) = name.strip_suffix(".rs") {
                files.insert(stem.to_string());
            }
        }
        let tasks: std::collections::BTreeSet<String> =
            Task::all().iter().map(|task| format!("{task:?}")).collect();
        assert_eq!(declared, files, "mod 声明与 tasks/ 目录文件不一致");
        assert_eq!(declared, tasks, "tasks! 列表与 mod 声明不一致");
    }

    // 错配的 #[path] 与模块名应被拒绝
    #[test]
    fn test_task_mod_mismatch_rejected() {
        let src = "#[path = \"tasks/分享.rs\"]\nmod 乐斗;\n";
        let err = parse_mod_declarations(src, "tasks/").unwrap_err();
        assert_eq!(err, "#[path] 文件名与模块名不一致：分享.rs");
    }
}
