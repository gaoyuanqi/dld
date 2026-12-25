//! 领取点亮和连线奖励

use serde::Deserialize;

use crate::dw::daledou::DaLeDou;

const TASK: &str = "圣诞有礼";

pub async fn run(d: &DaLeDou) {
    #[derive(Deserialize)]
    struct Query {
        result: String,
        msg: String,
        #[serde(default)]
        task_info: Vec<TaskInfo>, // 点亮奖励
        #[serde(default)]
        light_award: Vec<LightAward>, // 连线奖励
    }

    #[derive(Deserialize)]
    struct TaskInfo {
        task_id: String,
        status: String,
    }

    #[derive(Deserialize)]
    struct LightAward {
        index: String,
        status: String,
    }

    let data: Query = match d.get("cmd=newAct&subtype=136").await {
        Ok(v) => v,
        Err(e) => {
            d.log(TASK, &format!("{e}"));
            return;
        }
    };

    // 不在活动时间
    if data.result == "-1" {
        return;
    }

    if data.result != "0" {
        d.log(TASK, &data.msg);
        return;
    }

    // 领取点亮奖励
    for item in &data.task_info {
        if item.status == "1" {
            领取点亮奖励(d, &item.task_id).await;
        }
    }

    // 领取连线奖励
    for item in &data.light_award {
        if item.status == "1" {
            领取连线奖励(d, &item.index).await;
        }
    }
}

#[derive(Deserialize)]
struct Response {
    msg: String,
}

async fn 领取点亮奖励(d: &DaLeDou, id: &str) {
    // 领取奖励
    let cmd = format!("cmd=newAct&subtype=136&op=1&task_id={id}");
    let data: Response = match d.get(&cmd).await {
        Ok(v) => v,
        Err(e) => {
            d.log(TASK, &format!("{e}"));
            return;
        }
    };

    d.log(TASK, &data.msg);
}

async fn 领取连线奖励(d: &DaLeDou, index: &str) {
    // 领取奖励
    let cmd = format!("cmd=newAct&subtype=136&op=2&index={index}");
    let data: Response = match d.get(&cmd).await {
        Ok(v) => v,
        Err(e) => {
            d.log(TASK, &format!("{e}"));
            return;
        }
    };

    d.log(TASK, &data.msg);
}
