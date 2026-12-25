//! 签到奖励：每天领取
//!
//! 额外奖励金：所有签到奖励已领取时才领取
//!
//! 响应没有结束时间字段，如果错过一个签到奖励，那么永远拿不到奖励金

use serde::Deserialize;

use crate::dw::daledou::DaLeDou;

const TASK: &str = "双节签到";

pub async fn run(d: &DaLeDou) {
    let Some(data) = query(d).await else {
        return;
    };

    // 领取签到奖励
    for item in &data.gift_info {
        if item.status == "1" {
            领取(d, "1").await;
        }
    }

    // 奖励金已领取或者还不可领
    if data.doubi_status != "1" {
        return;
    }

    let Some(data) = query(d).await else {
        return;
    };

    // 领取奖励金
    if !data.gift_info.is_empty() && data.gift_info.iter().all(|item| item.status == "2") {
        领取(d, "2").await;
    }
}

#[derive(Deserialize)]
struct Query {
    result: String,
    msg: String,
    #[serde(default)]
    doubi_status: String, // 额外奖励金是否可领取
    #[serde(default)]
    gift_info: Vec<GiftInfo>,
}

#[derive(Deserialize)]
struct GiftInfo {
    #[serde(default)]
    status: String,
}

async fn query(d: &DaLeDou) -> Option<Query> {
    let data: Query = match d.get("cmd=newAct&subtype=135").await {
        Ok(v) => v,
        Err(e) => {
            d.log(TASK, &format!("{e}"));
            return None;
        }
    };

    // 不在活动时间
    if data.result == "-1" {
        return None;
    }

    if data.result != "0" {
        d.log(TASK, &data.msg);
        return None;
    }

    Some(data)
}

async fn 领取(d: &DaLeDou, op: &str) {
    #[derive(Deserialize)]
    struct Response {
        msg: String,
    }

    // 领取
    let cmd = format!("cmd=newAct&subtype=135&op={op}");
    let data: Response = match d.get(&cmd).await {
        Ok(v) => v,
        Err(e) => {
            d.log(TASK, &format!("{e}"));
            return;
        }
    };

    d.log(TASK, &data.msg);
}
