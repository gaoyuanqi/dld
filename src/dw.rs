//! 玩法层：任务调度与各玩法任务的实现
//!
//! 每个玩法任务位于 `tasks/` 下的同名模块，提供 `run(d: &DaLeDou)` 入口，
//! 并通过 [`tasks`] 中的 `tasks!` 宏登记与分发
//!
//! # 主要类型
//!
//! - [`daledou::DaLeDou`] — 任务执行上下文，绑定单个账号的配置和 HTTP 客户端
//! - [`tasks::Task`] — 所有可执行任务的枚举
//! - [`tasks::run_task`] — 根据任务枚举分发执行

pub mod daledou;
pub mod tasks;
