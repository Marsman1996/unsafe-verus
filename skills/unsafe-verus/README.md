# unsafe-verus

`unsafe-verus` 借助 KVerus 编写证明，用 Verus 检查 unsafe 操作及 unsafe trait 的实现。审计范围内的 Safety 注释逐条对应到规格和验证结果；无法形式化的条款须列明原因及尚缺的条件。

例如，安全封装调用 `get_unchecked` 时，须在每条到达路径证明 `i < slice.len()`。若 trait 的 `# Safety` 要求编解码还原原值，即使实现只含 safe Rust，也须把这个等式写成规格并检查每个适用实现。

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
