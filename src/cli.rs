//! 命令行解析：账号管理命令与任务子命令，任务命令支持 `-q` 指定单个 QQ
//!
//! # 示例
//!
//! ```text
//! dld 代玩              # 执行所有任务
//! dld 代玩 -q 123456    # 指定 QQ 执行
//! dld 帮派商会           # 单独执行帮派商会
//! ```

use std::io::{self, IsTerminal};

use anyhow::{Context, Result};
use clap::{Parser, Subcommand};

use crate::app::App;
use crate::dw::tasks::Task;

#[derive(Parser)]
#[command(
    version,
    about,
    after_help = r#"
所有任务命令（代玩、乐斗、武林等）都支持 -q 选项，用于指定单个 QQ 号。

示例：
  dld 登记
  dld 注销 123456
  dld 标准目录
  dld 同步配置
  dld 代玩
  dld 代玩 -q 123456
  dld 邪神秘宝
  dld 邪神秘宝 -q 123456
"#
)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

/// 共享的 -q 参数，用于指定单个 QQ 号
#[derive(clap::Args)]
struct QqArg {
    /// 指定单个 QQ 号
    #[arg(short, long)]
    qq: Option<String>,
}

/// 从「任务名 => 子命令帮助文案」生成 Command 枚举与 parse_args 分发
///
/// 新增任务需在宏调用列表加一行 `任务名 => "帮助文案",`，
/// 子命令变体、`-q` 参数与分发分支自动同步
macro_rules! task_commands {
    ($($任务:ident => $帮助:literal),* $(,)?) => {
        #[derive(Subcommand)]
        #[command(disable_help_subcommand = true)]
        enum Command {
            /// 从标准输入读取 Cookie，添加或更新账号
            登记,
            /// 从标准目录移除Cookie、配置、日志
            注销 { qq: String },
            /// 打印程序数据存储目录
            标准目录,
            /// 同步配置文件到最新格式，适配新版本
            同步配置,
            /// 执行下面列出的所有任务
            代玩 {
                #[command(flatten)]
                qq: QqArg,
            },
            $(
                #[doc = $帮助]
                $任务 {
                    #[command(flatten)]
                    qq: QqArg,
                },
            )*
        }

        /// 解析命令行并执行对应操作
        pub async fn parse_args() -> Result<()> {
            let cli = Cli::parse();
            let app = App::init()?;

            match cli.command {
                Command::登记 => {
                    while let Some(cookie) = read_cookie_from_stdin()? {
                        app.register(&cookie).await?;
                    }
                }
                Command::注销 { qq } => app.unregister(&qq)?,
                Command::标准目录 => app.print_std_dirs(),
                Command::同步配置 => app.update_config()?,
                Command::代玩 { qq } => app.run_all_task(qq.qq).await?,
                $(Command::$任务 { qq } => app.run_task(Task::$任务, qq.qq).await?,)*
            }

            Ok(())
        }
    };
}

task_commands! {
    分享 => "分享、斗神塔挑战、领奖、重置",
    乐斗 => "乐斗BOOS、心魔、师徒妻拜",
    武林 => "报名",
    侠侣 => "报名",
    群侠 => "报名",
    矿洞 => "挑战、领奖、开启副本",
    掠夺 => "掠夺、 领奖、报名、领取胜负奖励",
    踢馆 => "试炼、挑战、报名、领奖、领取排行奖励",
    许愿 => "领取、领取许愿奖励、许愿",
    历练 => "乐斗掉落佣兵碎片BOSS",
    幻境 => "乐斗、领取奖励",
    门派 => "万年寺、八叶堂、五花堂",
    会武 => "试炼、助威、兑换、领奖",
    背包 => "使用锦囊类、以宝箱结尾及配置的物品",
    结拜 => "报名无限制区、助威、领奖、领斗币",
    竞技场 => "免费挑战、领取奖励、兑换",
    十二宫 => "请猴王扫荡最高场景",
    抢地盘 => "免费攻占、每日奖励",
    侠客岛 => "优先太玄经、玄铁令",
    世界树 => "领取、免费温养",
    每日奖励 => "领取",
    每日宝箱 => "周四打开",
    邪神秘宝 => "高级和极品免费抽奖",
    华山论剑 => "免费挑战、领取段位奖励",
    巅峰之战 => "报名北派、领奖、征战",
    镖行天下 => "领取奖励、护送、拦截",
    群雄逐鹿 => "报名、领奖",
    画卷迷踪 => "准备完成进入战斗",
    任务 => "领取",
    帮派祭坛 => "转动转盘",
    梦想之旅 => "普通旅行、梦幻旅行、领取",
    问鼎天下 => "领奖、攻占、助威、古阵篇碎片兑换",
    帮派商会 => "领取、交易、兑换",
    武林盟主 => "领奖、报名、竞猜",
    全民乱斗 => "领取",
    侠士客栈 => "领取奖励、奇遇、领取食盒",
    江湖长梦 => "副本、兑换",
    深渊之潮 => "领取巡礼、秘境",
    时空遗迹 => "八卦、挑战、领奖、兑换探宝区",
    龙凰之境 => "报名、挑战、领奖、兑换",
    我的帮派 => "任务、供奉5次、帮战",
    门派邀请赛 => "报名、领取段位奖励、免费挑战、兑换",
    帮派远征军 => "攻击、领取岛屿和节点奖励",
    飞升大作战 => "优先报名单排、领奖",
    今日活跃度 => "回流、领取礼包",
    帮派黄金联赛 => "参与防守、参战、领奖",
    任务派遣中心 => "领取奖励、接受任务",
    领取徒弟经验 => "领取",
    仙武修真 => "领取、寻访",
    乐斗黄历 => "领取、占卜",
    器魂附魔 => "领取",
    兑换码 => "周四微信兑换",
    激运牌 => "领取、翻牌",
    猜单双 => "单双单双单",
    娃娃机 => "免费抓取一次",
    开学季 => "领取奖励",
    刮刮卡 => "领取、刮卡",
    吉利兑 => "领取、兑换",
    万圣节 => "点亮、反向历练、兑奖",
    乐斗驿站 => "领取淬火结晶*1",
    神魔转盘 => "免费幸运抽奖",
    登录有礼 => "领取登录和充值礼包",
    徽章战令 => "领取每日礼包",
    职业挑战 => "免费随机、挑战",
    挑战领奖 => "周四领取职业挑战排行奖励",
    斗境探秘 => "领取当天和累计奖励",
    深渊秘宝 => "三魂和七魄免费抽奖",
    活跃礼包 => "领取50、80活跃礼包",
    乐斗游记 => "领取积分、一键领取、兑换",
    浩劫宝箱 => "领取",
    周周礼包 => "领取",
    好礼提升 => "领取",
    幸运金蛋 => "砸金蛋",
    元武登高 => "领取",
    乐斗菜单 => "点单",
    幸运转盘 => "转动转盘",
    金秋回馈 => "领取",
    冬季回馈 => "领取",
    大侠回归 => "领取",
    登录商店 => "兑换",
    豪侠出世 => "领取",
    秘籍封印 => "领取秘籍和帮派礼包",
    中秋礼盒 => "领取礼盒和神秘礼物",
    乐斗能量 => "领取、反向历练",
    双节签到 => "领取签到和额外奖励金",
    新春礼包 => "周四领取",
    圣诞有礼 => "领取点亮和连线奖励",
    重阳太白诗会 => "口令提交、领取",
}

/// 从标准输入读取一行 Cookie，空行或 EOF 返回 None
fn read_cookie_from_stdin() -> Result<Option<String>> {
    if io::stdin().is_terminal() {
        eprint!("请粘贴 Cookie 后回车（空行结束）：");
    }

    let mut line = String::new();
    let bytes = io::stdin()
        .read_line(&mut line)
        .context("读取标准输入失败")?;
    if bytes == 0 {
        return Ok(None);
    }

    let cookie = line.trim();
    if cookie.is_empty() {
        return Ok(None);
    }
    Ok(Some(cookie.to_string()))
}

#[cfg(test)]
mod tests {
    use clap::CommandFactory;

    use super::*;

    // CLI 任务子命令与 Task 列表保持一致，防止新增任务漏加命令
    #[test]
    fn test_cli_task_commands_consistent() {
        let command = Cli::command();
        let cli_tasks: std::collections::BTreeSet<String> = command
            .get_subcommands()
            .map(|sub| sub.get_name().to_string())
            .filter(|name| {
                !matches!(
                    name.as_str(),
                    "登记" | "注销" | "标准目录" | "同步配置" | "代玩"
                )
            })
            .collect();
        let tasks: std::collections::BTreeSet<String> =
            Task::all().iter().map(|task| format!("{task:?}")).collect();
        assert_eq!(cli_tasks, tasks, "CLI 任务子命令与 Task 列表不一致");
    }
}
