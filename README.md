<div align="center">

[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](LICENSE)
[![CI](https://github.com/gaoyuanqi/dld/actions/workflows/ci.yml/badge.svg)](https://github.com/gaoyuanqi/dld/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/gaoyuanqi/dld)](https://github.com/gaoyuanqi/dld/releases)
[![Edition](https://img.shields.io/badge/edition-2024-blue.svg)](https://doc.rust-lang.org/edition-guide/rust-2024/)
[![MSRV](https://img.shields.io/badge/MSRV-%E2%89%A51.97.0-blue.svg)](https://releases.rs/)

<b>Q宠大乐斗个人版代玩辅助</b>

</div>

## 免责声明

- 本项目仅供个人学习与研究用途，请勿用于任何商业或非法用途
- 自动化操作可能违反游戏服务条款，使用可能导致账号受限或封禁，相关风险由使用者自行承担
- 本项目不涉及破解或修改游戏客户端，开发者不对使用本项目产生的任何后果负责
- 用户提交的账号 Cookie 仅存储在本地且以仅所有者可读写权限保存（Unix 下文件 0600、目录 0700），开发者不收集、不上传任何用户数据
- 最后更新：2026-12-20

## 安装

### cargo install

需要安装好 [Rust 工具链](https://rust-lang.org/zh-CN/)（≥1.97.0），从源码编译安装；目前开发环境使用 Rust 1.100.0

> 国内建议先配置 crates.io 镜像（中科大），在 `~/.cargo/config.toml` 写入：
>
> ```toml
> [source.crates-io]
> replace-with = 'ustc'
>
> [source.ustc]
> registry = "sparse+https://mirrors.ustc.edu.cn/crates.io-index/"
> ```

**一条命令安装（推荐）**

```bash
cargo install --git https://github.com/gaoyuanqi/dld.git --locked
```

**克隆后安装**

```bash
git clone https://github.com/gaoyuanqi/dld.git
cd dld
cargo install --path . --locked
```

> Android 用户可在 [Termux](https://termux.dev/) 中安装 Rust 工具链后，用上述任一命令安装

安装后 `dld` 命令可直接使用

### 验证安装

```bash
dld --version
```

输出类似 `dld x.y.z` 说明安装成功

## 快速开始

### 1. 帮助命令

```bash
dld -h
```

### 2. 登记账号

从浏览器复制大乐斗 Cookie（不要忘记两边加上双引号 `"`）：

```bash
dld 登记 "openId=xxx; accessToken=yyy; newuin=123456"
```

### 3. 执行任务

执行所有账号所有任务：

```bash
dld 代玩
```

> 每天可执行多次，建议每天 `8` 点、`13` 点、`20` 点之后各执行一次即可

### 同步配置

程序更新后执行此命令同步配置：

```bash
dld 同步配置
```

> 修改配置后也可运行此命令检查格式

### 打印数据目录

```bash
dld 标准目录
```

列出配置文件、日志等数据文件的位置

## 文档

生成并浏览 API 文档：

```bash
cargo doc --open
```

文档分层：

- **`cli`** — 命令行解析
- **`app`** — 应用编排与终端输出
- **`dw`** — 玩法层：任务调度与各玩法任务实现
- **`core`** — 核心层：配置管理、HTTP 客户端、日志、时钟、账号管理

## 常见问题

### 如何卸载？

```bash
cargo uninstall dld
```

### 如何获取大乐斗Cookie

大乐斗文字版链接：

```
https://dld.qzapp.z.qq.com/qpet/cgi-bin/phonepk?cmd=index
```

如果有电脑，可以从浏览器开发者工具里面直接复制

还有一个更便捷的方式，以安卓为例：

1、首先应用商店安装 `Via浏览器` 并将其设为默认浏览器

2、然后使用Via访问大乐斗文字版链接，选择 `一键登录`，不要选择账号密码登录

3、成功登录后等待5秒，Via左上角会出现一个类似 `✓` 的图标，点击它

4、可以看到一个 `查看cookies`，复制里面的cookie即可

### 大乐斗 JSON 接口域名

程序只使用json接口域名：

```
https://fight.pet.qq.com/cgi-bin/petpk?
```

程序不会使用文字版域名：

```
https://dld.qzapp.z.qq.com/qpet/cgi-bin/phonepk?
```

而且它们的 `cmd=` 参数并不总是一致

### 大乐斗Cookie失效

例子：

```
00:00:00 | 123456 | xx：(-5) 登陆校验失败，建议使用微端或其他浏览器登录游戏
```

不一定失效，可能服务端误判或者极个别任务返回 `-5` 状态码，应该重新执行命令来确认

### 响应格式异常

例子：

```
00:00:00 | 123456 | xx：响应格式异常（cmd=xx）：xx
```

原因：系统繁忙、等级太低任务未开放、帮派门派问题

## 许可证

[MIT](LICENSE) © 2026 雨园

本项目基于 MIT 许可证开源，可自由使用、修改和分发

## 问题反馈

遇到问题请到 [GitHub Issues](https://github.com/gaoyuanqi/dld/issues) 提交反馈

## 参与贡献

### 提交缺失诗句

游戏新增诗句而工具报「诗句库未收录」时，欢迎直接提交 PR 补充：

1. 编辑 `src/dw/tasks/chong_yang_tai_bai_shi_hui.rs`，把 `("上句", "下句")` 格式的诗对追加到 `诗句` 常量，五言跟在五言组末尾、七言跟在七言组末尾
2. 运行 `cargo fmt && cargo clippy -- -D warnings && cargo test` 验证（分组或配对不对测试会报错）
3. 提交 PR，CI 会自动检查格式与全部测试
