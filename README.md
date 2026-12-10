# unsafe-verus

本仓库提供用于 Rust unsafe 代码定向验证的 Codex skill。KVerus 子模块提供迁移和编写证明的工作流，Verus 可执行文件负责运行验证。

## 初始化依赖

在本仓库根目录运行以下命令，检出仓库锁定的 KVerus 版本。拉取更新后，也可用同一命令同步子模块。

```sh
git submodule update --init --recursive
```

KVerus 的默认位置为 `third_party/KVerus`。另行准备目标 Rust 项目使用的 Verus 工具链。如果 Verus 已在 `PATH` 中，可运行 `verus --version` 检查版本；也可以在调用 skill 时通过 `verus_path` 指定可执行文件。

## 在 Codex 中使用

在本仓库根目录运行 `realpath skills/unsafe-verus/SKILL.md` 获取入口文件的绝对路径。在目标 Rust 项目的 Codex 会话中，指定该文件并给出待验证目标即可，例如：

```text
请使用 /path/to/unsafe-verus/skills/unsafe-verus/SKILL.md 验证 src/lib.rs
```

具体的验证范围、调用参数与示例见 [unsafe-verus 使用说明](skills/unsafe-verus/README.md)。
