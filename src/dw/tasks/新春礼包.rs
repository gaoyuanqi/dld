//! 周四领取

use jiff::civil::Weekday;
use serde::Deserialize;

use crate::core::clock;
use crate::dw::daledou::DaLeDou;

const TASK: &str = "新春礼包";

pub async fn run(d: &DaLeDou) {
    // 不是星期四
    if clock::now().weekday() != Weekday::Thursday {
        return;
    }

    #[derive(Deserialize)]
    struct Query {
        result: String,
        msg: String,
        #[serde(default, rename = "giftDesc")]
        gift_desc: Vec<GiftDesc>,
    }

    #[derive(Deserialize)]
    struct GiftDesc {
        #[serde(rename = "giftId")]
        gift_id: String,
        #[serde(rename = "hasGot")]
        has_got: String,
    }

    let data: Query = match d.get("cmd=xinChunGift&subtype=1").await {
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

    for item in &data.gift_desc {
        if item.has_got == "0" {
            领取(d, &item.gift_id).await;
        }
    }
}

async fn 领取(d: &DaLeDou, id: &str) {
    #[derive(Deserialize)]
    struct Response {
        msg: String,
    }

    // 领取
    let cmd = format!("cmd=xinChunGift&subtype=2&giftid={id}");
    let data: Response = match d.get(&cmd).await {
        Ok(v) => v,
        Err(e) => {
            d.log(TASK, &format!("{e}"));
            return;
        }
    };

    d.log(TASK, &data.msg);
}
