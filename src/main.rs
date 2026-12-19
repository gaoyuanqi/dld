//! 可执行文件入口：调用命令行解析，失败时输出错误信息并以非零码退出

use dld::cli;

#[tokio::main]
async fn main() {
    if let Err(e) = cli::parse_args().await {
        eprintln!("\n失败信息：\n {e:#}");
        std::process::exit(1);
    }
}
