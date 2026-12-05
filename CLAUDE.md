# 项目概述

Q宠大乐斗个人版代玩辅助

# 沟通方式

- 所有输出使用中文
- 不明确的问题要提问，不做猜测
- 改代码前先对齐：用户描述问题或提需求时，先复述理解并给出方案（附理由），等用户明确同意再动手；收到「加上」「提交」等明确指令时直接执行
- 外部审查报告/建议逐条实测验证后再采信，不直接照单全收

# Rust 规范

- 禁止 `unsafe`、`.unwrap()`、`.expect()`（Cargo.toml 已配置 lint），测试除外
- 错误处理统一用 `anyhow::Result`，上下文附加用 `.context()`，提前返回用 `anyhow::bail!()`
- 优先用 `let-else` 和 `?` 提前返回，避免深层嵌套
- 注释和文档字符串使用中文
- 文档字符串（`///`、`//!`）末尾不加中文句号
- 每次改动后执行 `cargo fmt && cargo clippy -- -D warnings && cargo test`，警告视为错误
- `.with_context()`：给底层错误附加上下文，不丢原始信息。用于 I/O、解析失败
- `bail!()`：自己造新错误直接返回。用于业务逻辑判断

# 关键模式

## 敏感文件权限

- 敏感数据文件（Cookie 等）0600、数据目录 0700，仅所有者可读写
- 权限操作仅 Unix：用 `#[cfg(unix)]` 包裹（Windows 上 `set_permissions` 是只读标志，乱设会锁死文件）
- 新文件用 `OpenOptions::mode(0600)` 创建即收紧；已存在文件必须显式 `set_permissions` 收紧（`mode` 只对新文件生效）
- 启动时幂等收紧，覆盖老用户升级前创建的宽松权限文件

## 安装脚本

- SHA256SUMS 仅发布 GitHub（独立信任根），Gitee 侧不携带校验文件
- 校验失败必须 fail-closed 拒绝安装；显式跳过开关（`SKIP_VERIFY=1` / `-SkipVerify`）默认关闭，不得静默降级
- 脚本改动后验证：CI 自动跑 dash -n / PowerShell Parser 语法检查；install-verify.yml 由 release 发布/每周定时/手动 dispatch 触发，行为变更需手动 dispatch 实测
- 负向测试必须断言拒绝原因（校验失败），仅断言退出码会掩盖参数/网络错误

## HTTP 请求

- 大乐斗接口返回 GBK 编码 JSON，解码用 `encoding_rs::GBK.decode()`
- 接口返回码 `result = "-5"` → Cookie 失效；`result = "-10086"` → 系统维护
- reqwest `.send()` 失败的错误信息自带 URL（`error sending request for url (…)`），错误文案中无需再拼接 URL
- 接口偶发返回空响应体（如玩法临时下线），client 层统一报「接口返回空响应（URL），可能不在活动时间」
- JSON 解析失败分两层：语法层（GBK 解码、脏数据清洗）在 client 层报「含非法字符」并附响应片段；结构层（反序列化到任务结构体）在 daledou 层报「响应格式异常」

## 配置管理

### 全局配置 vs 账号配置

- **全局配置**：`<data_dir>/global_config.json`，所有账号共享（如兑换码、八卦迷阵方向），代码在 `src/core/config/global.rs`
- **账号配置**：`<data_dir>/config/<qq>.json`，每 QQ 独享（如矿洞楼层、模式），配置根在 `src/core/config.rs`，各任务配置在 `src/core/config/<任务拼音>.rs`（与 `dw/tasks` 同名对应）
- 入口 `config.rs` 通过 `pub use` 重导出，外部路径保持 `crate::core::config::Xxx` 不变
- `validate_range!` 宏定义在 `config.rs` 顶部，必须位于子模块声明之前（宏文本作用域），不得移到文件后半

### 新增配置

先判断是否该进配置：用户可调的旋钮才进配置，题库/查表类数据（诗句、对联等）放代码常量

1. 定义配置结构体，派生 `Debug, Default, Deserialize, Serialize`，加 `#[serde(default)]`
2. 子结构体挂到 `GlobalConfig` 或 `AccountConfig` 下即可；新增顶层配置类型才需要 `impl UpdatableConfig` 并实现 `section_title()`（目前仅全局/账号两种，几乎不会新增）。任务配置放 `src/core/config/<任务拼音>.rs`，并在 `config.rs` 的 `mod` 与 `pub use` 两处登记（漏一处会编译失败）
3. 需要字段取值范围校验时 override `validate()`，范围校验用 `validate_range!` 宏，其余用 `bail!()`
4. 子结构体的 `validate()` 不会自动被调，需在父结构体的 `validate()` 里手动 `self.xxx.validate()?;`。漏挂不会编译失败（静默不校验），需靠 `config.rs` 的 `test_account_config_load_validate_all_hooked` 整合测试锁定：每加一个带校验的账号配置，同步补一条用例
5. `load`/`update`/`create_default` 由 trait 默认实现提供
6. `dld 同步配置` 同时更新全局配置和所有已登记账号的配置；注意字典（map）字段不做键级合并，避免用字典存需增长的集合

## 任务执行

- 不在启动时预检 Cookie，由任务首次 HTTP 请求自然触发失效检测
- 遇 Cookie 失效或系统维护自动 bail，终止当前账号后续任务
- 任务执行完成后统一打印成功/失败统计和耗时：`5/5 个账号全部执行成功，耗时 12s`
- 失败时显示 QQ 和错误原因，便于定位
- 任务时间判断统一走 `crate::core::clock::now()`（固定上海时区），禁止直接用 `ZonedDateTime::now()`（系统时区，非东八区机器星期判断会偏一天）
- 任务完成后自动清理过期日志（按 `日志保留天数`）
- 任务代码日志统一走 `d.log()`，禁止在任务中直接 println/写日志文件（同步 I/O 会阻塞 tokio worker 线程）

### 新增任务

- 任务模块放 `src/dw/tasks/<拼音>.rs`，在 `tasks.rs` 的 `tasks!` 宏调用中加一行 `任务名 => 模块名,`
- 任务模块文件顶部写 `//!` 模块文档（玩法名称及一句话说明）
- 枚举变体、`Task::all()`、`run_task` 分发三处自动生成，无需手写
- 同步更新 `test_task_all_count` 中的任务数量断言
- 查表类任务（提示→答案）用内置常量，双向可查 + 同长度成组测试锁定数据（见 README 参与贡献）

## CI workflow

- ci.yml 配了 concurrency：同一 PR / 分支连续 push 取消旧运行；release.yml 禁止加（发布流程被取消是事故）
- clippy 不加 `--all-targets`：测试代码按规范允许 unwrap（Rust 规范「测试除外」依赖默认目标检查实现），加了会立即报大量 unwrap_used 错误
- audit.yml 依赖审计非阻断（continue-on-error）：advisory 是外部时间驱动事件，与代码变更无关，不卡 bugfix 合入，红标即告警
- Dependabot：开 alerts / security updates / grouped security updates / malware alerts；不开 version updates（定期 PR 烧 4 OS 矩阵）和 automatic dependency submission（Rust 不在支持生态，Cargo.lock 已静态解析）
- ci.yml 触发 paths 不含 README 与 workflow 文件本身：纯文档/workflow 改动不触发 CI

## Gitee 镜像

- `gitee-mirror.yml`：push main 自动同步代码到 Gitee 镜像
- `release.yml` 的 gitee-sync job：发版自动同步 Release + 5 平台附件（并行上传）
- Gitee 支持 latest 下载路由（`/releases/download/latest/` 已实测可用），install.sh 直拼 URL 无需 API 解析
- Gitee API 偶发瞬时 404，workflow 中清理类步骤保持 best-effort 容错
- Gitee 侧 issue/PR 已关闭，反馈引导至 GitHub Issues

## MSRV

- Cargo.toml 的 `rust-version` 声明 MSRV，依赖解析以此为界；`cargo update` 不更新 MSRV 过线的依赖是预期行为，输出会显示「highest Rust X compatible」
- ci.yml 的 `msrv-check` job 用声明版本实测编译，防止代码或依赖悄悄过线
- 上调 MSRV 需同步改三处：Cargo.toml（`rust-version`）、ci.yml（`msrv-check` 的 toolchain 版本）、README（badge、安装说明、开发环境版本）

# Git Commit 规范

```
type: 中文描述
```

| type | 用途 |
|------|------|
| `feat` | 新功能 |
| `fix` | 修复 bug |
| `refactor` | 重构（不改变功能行为） |
| `docs` | 文档变更 |
| `chore` | 杂务 |
| `perf` | 性能优化 |

- 标题不超过 50 字符，中文描述

# 发布流程

- 用户说「发版」时，先提议版本号（默认补丁位 +1，如 0.1.0 → 0.1.1），用户确认后执行
- 本地运行 `cargo audit`：有漏洞先修复再发版，unmaintained/unsound 告警不阻断（release.yml 的审计 job 会兜底校验）
- 改 `Cargo.toml` 版本号，`cargo check` 同步 `Cargo.lock`
- 执行 `cargo fmt && cargo clippy -- -D warnings && cargo test`
- 提交 `chore: 版本号 x.y.z`，打 tag `vx.y.z` 并推送 main 与 tag
- tag 与版本号必须一致（release.yml 会校验），推 tag 即触发公开 Release，推送前需用户确认
- tag 必须打在 main 上的 commit：tag 指向分支外 commit 时 GitHub Actions 静默不触发 Release workflow

# TDD

- 新功能/缺陷修复：先写失败测试（red），再写最小实现（green），一次一个切片
- 纯重构不属于 red-green 循环：先补测试锁定行为，重构后测试保持绿色
- 测试只走公共接口，不测私有实现
- 适用范围：core/ 模块和任务中提取的纯逻辑（解析、筛选、判定、校验）
- 不适用范围：HTTP 编排主流程和接口实际行为，靠实测验证

# 代码风格

- 可见性最小化：`publish = false`，模块间共享用 `pub(crate)`，不对 crate 外暴露
- 配置字段优先用中文标识符与 JSON 键名一致；键名含特殊字符（`*`、`type` 等）时用英文标识符加 `#[serde(rename)]`；其余代码遵循 Rust 命名惯例
- 不轻易加第三方依赖，优先标准库
- 依赖版本声明：1.0+ 的包用主版本号简写（`serde = "1"`）；0.x 的包保留两段（`reqwest = "0.13"`），简写成 `"0"` 会解析到 0.0.x
- 测试内联在文件底部 `#[cfg(test)] mod tests`
- 错误信息两层结构：底层错误「描述（定位）：细节」（如 `接口返回空响应（{url}），可能不在活动时间`）；任务日志「值 => 描述」（如 `{show_poetry} => 诗句库未收录`），值在前便于快速定位
- install.sh 保持 POSIX sh：trap 清理函数须保证退出码为 0（用 if 包裹），否则 dash 会把 trap 退出码当作脚本退出码
