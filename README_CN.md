# FusionBrew

[English](README.md)

鸿蒙电脑包管理器，目前支持本地清单校验和精确选包，不执行安装。

## 本地验证

依赖：Git、Make、Python 3.11+、stable Rust (edition 2024), rustfmt and Clippy。

```sh
make setup
make check
```

`make lint` 检查格式，`make test` 执行测试，`make build` 构建，`make clean` 清理输出。

主分支和拉取请求执行检查。`v*` 标签通过验证后归档制品，不自动发布到生产环境。

许可：[点击查看](LICENSE)。

客户端读取 `tap-index.json`，校验每份清单摘要并计算存储路径，不验证发布者身份或执行安装。

## 工程规范

[成员与 Agent 统一规范](AGENTS.md) · [提交与评审流程](CONTRIBUTING.md)
