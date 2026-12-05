//! 统一时钟
//!
//! 游戏按北京时间（UTC+8）运营，固定上海时区，避免部署机器系统时区差异

use jiff::Timestamp;
use jiff::ZonedDateTime;
use jiff::tz::TimeZone;

/// 当前北京时间
pub(crate) fn now() -> ZonedDateTime {
    to_beijing(Timestamp::now())
}

/// 时间戳转北京时间
fn to_beijing(ts: Timestamp) -> ZonedDateTime {
    let Ok(tz) = TimeZone::get("Asia/Shanghai") else {
        // IANA 数据库必含上海，理论不可达；兜底系统时区
        return ts.to_zoned_datetime(TimeZone::system());
    };
    ts.to_zoned_datetime(tz)
}

#[cfg(test)]
mod tests {
    use super::*;
    use jiff::civil::Weekday;

    // 统一时钟固定上海时区
    #[test]
    fn test_now_uses_shanghai() {
        assert_eq!(now().time_zone().iana_name(), Some("Asia/Shanghai"));
    }

    // UTC 零点转北京时间同日 08:00
    #[test]
    fn test_to_beijing_utc_midnight() {
        let ts = "2026-01-01T00:00:00Z".parse::<Timestamp>().unwrap();
        let bj = to_beijing(ts);
        assert_eq!(
            (bj.year(), bj.month(), bj.day(), bj.hour(), bj.minute()),
            (2026, 1, 1, 8, 0)
        );
    }

    // 跨日：UTC 23:30 转北京时间次日 07:30，星期同步变化
    #[test]
    fn test_to_beijing_cross_day() {
        // 2026-01-01 是星期四
        let ts = "2026-01-01T23:30:00Z".parse::<Timestamp>().unwrap();
        let bj = to_beijing(ts);
        assert_eq!(
            (bj.month(), bj.day(), bj.hour(), bj.minute()),
            (1, 2, 7, 30)
        );
        assert_eq!(bj.weekday(), Weekday::Friday);
    }

    // 夏季偏移仍为 +8（上海无夏令时）
    #[test]
    fn test_to_beijing_summer_no_dst() {
        let ts = "2026-07-01T00:00:00Z".parse::<Timestamp>().unwrap();
        let bj = to_beijing(ts);
        assert_eq!((bj.month(), bj.day(), bj.hour()), (7, 1, 8));
    }
}
