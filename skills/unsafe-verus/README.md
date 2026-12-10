# unsafe-verus

`unsafe-verus` 是一个 Codex skill，借助 KVerus 编写证明，用 Verus 检查 Rust 中可能导致未定义行为（UB）的 unsafe 操作。它从每个操作的安全前提出发，只验证建立或维持这些前提所需的函数和性质，以缩小验证范围。

例如，安全封装检查索引后调用 `get_unchecked` 时，skill 会验证每条到达该调用的路径都满足 `i < slice.len()`。只有后续 unsafe 操作依赖返回值时，才需要为该值补充规格。验证结果会指出具体调用点、已证明的前提、依赖的外部契约和未覆盖的条件。

## 使用

完成[仓库环境配置](../../README.md)后，在目标 Rust 项目的 Codex 会话中调用该 skill。将示例路径替换为实际的 Verus 可执行文件路径。

```text
$unsafe-verus target=src/lib.rs verus_path=/opt/verus/verus
```

| 参数 | 含义 |
| --- | --- |
| `target` | 待验证的 crate、模块、文件或函数。 |
| `verus_path` | Verus 可执行文件路径。省略时使用项目配置，独立运行时从 `PATH` 查找。 |
| `kverus_path` | KVerus 仓库路径。默认为本仓库的 `third_party/KVerus`。单独复制 skill 后，可用此参数指定 KVerus 的位置。 |

显式传入的相对路径以调用时的工作目录为基准。
