//! 掠夺
//!
//! 周二掠夺、领奖；其它时间报名、领取胜负奖励
//!
//! 循环掠夺逻辑：
//! 1. 初始目标战力 = 配置的 `目标战力`
//! 2. 每次查询所有粮仓，找到第一个防守者战力 ≤ 当前目标战力的粮仓，对其进行掠夺
//! 3. 掠夺成功后，**重新查询** 粮仓状态（不提升目标战力），继续按相同目标战力寻找下一个可掠夺目标
//! 4. 若当前所有粮仓的防守者战力均高于当前目标战力：
//!    - `战力增量` > 0：目标战力 += `战力增量`，重复上述过程（上限 99999）
//!    - `战力增量` = 0：直接停止

use std::time::Duration;

use anyhow::{Result, bail};
use serde::Deserialize;
use tokio::time;

use crate::dw::daledou::DaLeDou;

const TASK: &str = "掠夺";
const MAX_POWER: u32 = 99999;

#[derive(Deserialize)]
struct Response {
    result: String,
    msg: String,
}

/// 粮仓战况
#[derive(Deserialize)]
struct ForageWarState {
    blood: String,            // 血量
    resurgence_times: String, // 剩余复活次数
    granary_info: Vec<GranaryInfo>,
}

/// 粮仓信息
#[derive(Deserialize)]
struct GranaryInfo {
    id: String,                 // 粮仓id
    situation: String,          // 是否已占领该粮仓
    defend_list: Vec<Defender>, // 防守列表
}

/// 防守者
#[derive(Deserialize)]
struct Defender {
    power: String, // 战力
}

pub async fn run(d: &DaLeDou) {
    #[derive(Deserialize)]
    struct Query {
        result: String,
        msg: String,
        #[serde(default)]
        status: String,
        #[serde(default)]
        time: String, // 战斗状态
        #[serde(default)]
        signup: String, // 是否可报名
        #[serde(default)]
        gift: String, // 是否可领取胜负奖励
    }

    let data: Query = match d.get("cmd=forage_war").await {
        Ok(v) => v,
        Err(e) => {
            d.log(TASK, &format!("{e}"));
            return;
        }
    };

    if data.result != "0" {
        d.log(TASK, &data.msg);
        return;
    }

    // 战斗期
    if data.time == "2" {
        if !data.status.ends_with("未报名") {
            掠夺(d).await;
            领奖(d).await;
        }
        return;
    };

    // 可报名
    if data.signup == "1" {
        报名(d).await;
    };

    // 可领取
    if data.gift == "1" {
        领取胜负奖励(d).await;
    }
}

async fn 掠夺(d: &DaLeDou) {
    let mut target_power = d.config().掠夺.目标战力;
    let power_increment = d.config().掠夺.战力增量;
    'outer: loop {
        let data: ForageWarState = match d.get("cmd=forage_war&subtype=3").await {
            Ok(v) => v,
            Err(e) => {
                d.log(TASK, &format!("{e}"));
                return;
            }
        };

        // 复活次数且血量为0
        if data.resurgence_times == "0" && data.blood.starts_with("0/") {
            return;
        }

        match 选择目标(&data.granary_info, target_power) {
            Err(e) => {
                d.log(TASK, &format!("{e}"));
                return;
            }
            Ok(Some(id)) => {
                if !执行掠夺(d, id).await {
                    return;
                }

                // 回到loop开头重新获取数据
                continue 'outer;
            }
            Ok(None) => {}
        }

        // 战力增量为 0 或超过上限表示找不到就停止
        let Some(next_power) = 下一个目标战力(target_power, power_increment) else {
            return;
        };
        target_power = next_power;
        d.log(TASK, &format!("目标战力 => {}", target_power));
    }
}

/// 从粮仓列表中选出第一个可掠夺的粮仓 id
///
/// 跳过已占领或无人防守的粮仓；首位防守者战力解析失败或数值异常时返回错误，
/// 战力高于目标战力时跳过
fn 选择目标(granary_info: &[GranaryInfo], target_power: u32) -> Result<Option<&str>> {
    for item in granary_info {
        // 已占领或者防守列表为空
        if item.situation == "1" || item.defend_list.is_empty() {
            continue;
        }

        // 该粮仓第一个成员
        let first = &item.defend_list[0];
        let first_power: f64 = match first.power.parse() {
            Ok(v) => v,
            Err(e) => bail!("解析 power 字段失败：{e}"),
        };

        if first_power < 0.0 || !first_power.is_finite() {
            bail!("power 数值异常：{first_power}");
        }

        // 高于目标战力
        if first_power as u32 > target_power {
            continue;
        }

        return Ok(Some(&item.id));
    }

    Ok(None)
}

/// 当前目标战力下无目标时计算下一个目标战力，返回 None 表示停止
fn 下一个目标战力(target_power: u32, power_increment: u32) -> Option<u32> {
    if power_increment == 0 {
        return None;
    }
    let next = target_power.checked_add(power_increment)?;
    if next > MAX_POWER {
        return None;
    }
    Some(next)
}

async fn 执行掠夺(d: &DaLeDou, id: &str) -> bool {
    // 掠夺
    let cmd = format!("cmd=forage_war&subtype=4&gra_id={}", id);
    let data: Response = match d.get(&cmd).await {
        Ok(v) => v,
        Err(e) => {
            d.log(TASK, &format!("{e}"));
            return false;
        }
    };

    if data.result != "0" {
        d.log(TASK, &data.msg);
        return false;
    };

    挑战记录(d).await;
    time::sleep(Duration::from_millis(1500)).await;

    true
}

async fn 挑战记录(d: &DaLeDou) {
    #[derive(Deserialize)]
    struct QueryRecord {
        result: String,
        msg: String,
        #[serde(rename = "feedDes")]
        feed: Vec<FeedDes>,
    }

    #[derive(Deserialize)]
    struct FeedDes {
        #[serde(rename = "feedDes")]
        des: String,
    }

    // 挑战记录
    let data: QueryRecord = match d.get("cmd=forage_war&subtype=7").await {
        Ok(v) => v,
        Err(e) => {
            d.log(TASK, &format!("{e}"));
            return;
        }
    };

    if data.result != "0" {
        d.log(TASK, &data.msg);
        return;
    };

    if let Some(feed) = data.feed.first() {
        d.log(TASK, &feed.des);
    }
}

async fn 领奖(d: &DaLeDou) {
    // 领奖
    let data: Response = match d.get("cmd=forage_war&subtype=5").await {
        Ok(v) => v,
        Err(e) => {
            d.log(TASK, &format!("{e}"));
            return;
        }
    };

    d.log(TASK, &data.msg);
}

async fn 报名(d: &DaLeDou) {
    // 报名
    let data: Response = match d.get("cmd=forage_war&subtype=1").await {
        Ok(v) => v,
        Err(e) => {
            d.log(TASK, &format!("{e}"));
            return;
        }
    };

    d.log(TASK, &data.msg);
}

async fn 领取胜负奖励(d: &DaLeDou) {
    // 领取胜负奖励
    let data: Response = match d.get("cmd=forage_war&subtype=6").await {
        Ok(v) => v,
        Err(e) => {
            d.log(TASK, &format!("{e}"));
            return;
        }
    };

    d.log(TASK, &data.msg);
}

#[cfg(test)]
mod tests {
    use super::*;

    // 构造粮仓：situation 是否已占领，powers 为防守列表战力
    fn granary(id: &str, situation: &str, powers: &[&str]) -> GranaryInfo {
        GranaryInfo {
            id: id.to_string(),
            situation: situation.to_string(),
            defend_list: powers
                .iter()
                .map(|p| Defender {
                    power: p.to_string(),
                })
                .collect(),
        }
    }

    // ─── 选择目标 ───

    // 跳过已占领与无人防守的粮仓，选第一个可选目标
    #[test]
    fn test_select_target_skips_occupied_and_empty() {
        let list = [
            granary("a", "1", &["100"]),        // 已占领
            granary("b", "0", &[]),             // 无人防守
            granary("c", "0", &["100", "200"]), // 只看首位防守者
            granary("d", "0", &["50"]),
        ];
        assert_eq!(选择目标(&list, 100).unwrap(), Some("c"));
    }

    // 首位防守者战力 ≤ 目标战力可选，高于则跳过
    #[test]
    fn test_select_target_threshold() {
        let list = [
            granary("a", "0", &["1001"]),
            granary("b", "0", &["1000.9"]), // 截断后 1000，不超过目标
        ];
        assert_eq!(选择目标(&list, 1000).unwrap(), Some("b"));
        assert_eq!(选择目标(&list, 1001).unwrap(), Some("a"));
    }

    // 全部高于目标战力或被跳过时返回 None
    #[test]
    fn test_select_target_none_above_threshold() {
        let list = [granary("a", "0", &["2000"]), granary("b", "1", &["1"])];
        assert_eq!(选择目标(&list, 1000).unwrap(), None);
    }

    // 战力解析失败立即报错
    #[test]
    fn test_select_target_parse_error() {
        let list = [granary("a", "0", &["abc"]), granary("b", "0", &["1"])];
        let msg = 选择目标(&list, 1000).unwrap_err().to_string();
        assert!(msg.contains("解析 power 字段失败"), "{msg}");
    }

    // 负数与非有限战力立即报错
    #[test]
    fn test_select_target_invalid_power() {
        for power in ["-1", "NaN", "inf"] {
            let list = [granary("a", "0", &[power])];
            let msg = 选择目标(&list, 1000).unwrap_err().to_string();
            assert!(msg.contains("power 数值异常"), "{power} => {msg}");
        }
    }

    // 空列表返回 None
    #[test]
    fn test_select_target_empty() {
        assert_eq!(选择目标(&[], 1000).unwrap(), None);
    }

    // ─── 下一个目标战力 ───

    #[test]
    fn test_next_target_power() {
        // 增量为 0 不递增
        assert_eq!(下一个目标战力(1000, 0), None);
        // 正常递增
        assert_eq!(下一个目标战力(1000, 500), Some(1500));
        // 恰好到上限 99999 仍可用
        assert_eq!(下一个目标战力(99000, 999), Some(99999));
        // 超过上限停止
        assert_eq!(下一个目标战力(99000, 1000), None);
        // 初始即上限
        assert_eq!(下一个目标战力(99999, 1), None);
        // u32 溢出停止
        assert_eq!(下一个目标战力(u32::MAX, 1), None);
    }
}
