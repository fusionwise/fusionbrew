# FusionBrew

[English](README.md)

鸿蒙电脑包管理器。客户端支持本地清单校验、精确选包，以及在 Unix 上显式将已验证的本地归档安装到可信私有目录。

## 本地验证

依赖：Git、Make、Python 3.11+、stable Rust (edition 2024), rustfmt and Clippy。

```sh
make setup
make check
```

`make lint` 检查格式，`make test` 执行测试，`make build` 构建，`make clean` 清理输出。

主分支和拉取请求执行检查。`v*` 标签通过验证后归档制品，不自动发布到生产环境。

许可：[点击查看](LICENSE)。

客户端读取 `tap-index.json`，校验每份清单摘要并计算存储路径，不验证发布者身份。

显式本地安装按 Formula 校验归档，只接受受限文件布局，先暂存并验证，再原子切换 `current/<name>`。升级被拒绝时保留已激活版本。存储路径按版本和归档摘要区分。

```sh
cargo run -p fbrew-cli -- install /path/to/core-tap ripgrep \
    --archive /path/to/ripgrep.tar.gz --prefix /path/to/private-prefix
```

目标目录必须是组用户和其他用户不可访问的真实目录，或是父目录已存在的新路径。已有 store、current、包和版本父目录也必须是私有真实目录，拒绝符号链接父目录。支持相对目标路径，激活链接使用绝对目标。该命令只消费本地 Tap 和归档，不负责下载、签名验证、系统命令安装、独立回退命令，也不证明真机可执行。

## 工程规范

[成员与 Agent 统一规范](AGENTS.md) · [提交与评审流程](CONTRIBUTING.md)
