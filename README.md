# unsafe-verus

[unsafe-verus](skills/unsafe-verus/SKILL.md) 是一个用于 Rust 定向形式化验证的 Codex 技能。它从 `unsafe` 操作和 `unsafe trait` 实现出发，沿调用链检查**每条执行路径如何满足安全条件**。

技能确定验证目标和调用范围，按需借助 [KVerus](third_party/KVerus) 迁移代码、编写规格和修复证明，再用 [Verus](https://github.com/verus-lang/verus) 逐个函数验证。

![unsafe-verus 定向验证流程。分别核对 Rust 规则与项目 Safety 注释，沿调用链回溯，编写规格和证明，逐函数验证并汇总结果。](docs/unsafe-verus-workflow.svg)

## 验证目标从哪里来

- **Rust 规则和 API 契约**规定了避免未定义行为（UB）所需的条件。即使代码没有安全注释，技能也会对照 [Rust UB 核对表](skills/unsafe-verus/references/rust-ub.md) 和目标工具链的 API 文档，列出每个操作的安全前提。
- **项目的安全契约**来自 `# Safety`、`// SAFETY:` 和其他明确陈述安全条件的注释。例如，若 `unsafe trait` 要求编解码后还原原值，验证就要覆盖每个适用实现的往返等式，即使方法体只用了 safe Rust。

调用者的义务写成 `requires`，实现者的承诺写成 `ensures` 或不变量，局部安全断言在操作发生处证明。涉及共享状态时，还要检查哪些写入、所有权转移或析构会让条件失效。

## 谁保证切片索引有效？

[完整示例](examples/lookup.rs) 中，公开函数 `lookup` 接受任意索引，内部函数 `read_at` 用 `get_unchecked` 读取一个字节。

```rust
/// # Safety
/// 调用者必须保证 i < xs.len()。
unsafe fn read_at(xs: &[u8], i: usize) -> u8
    requires i < xs.len(),
{
    unsafe { *xs.get_unchecked(i) }
}

pub fn lookup(xs: &[u8], i: usize) -> Option<u8> {
    if i >= xs.len() {
        return None;
    }
    // SAFETY: 前面的分支排除了所有越界索引。
    Some(unsafe { read_at(xs, i) })
}
```

从 `xs.get_unchecked(i)` 回溯到 `lookup`，可以把 `i < xs.len()` 这个条件拆成两个验证任务。

| 验证顺序 | 函数 | 要证明的性质 |
| --- | --- | --- |
| 1 | `read_at` | 在 `requires i < xs.len()` 成立时，调用 `xs.get_unchecked(i)` 满足其索引前提。 |
| 2 | `lookup` | 对任意输入，越界分支都会提前返回，因此每条到达 `read_at` 的路径都满足此前提。 |

在仓库根目录用已配置好的 Verus 运行示例。

```sh
verus examples/lookup.rs --crate-type lib
```

```text
verification results:: 2 verified, 0 errors
```

以上结果来自 Verus `0.2026.12.20.966418d`。两个函数都通过了索引安全验证。若还要证明 `lookup` 返回的字节等于切片中的对应元素，需要另写返回值的后置条件。

## 在 Codex 中使用

### 1. 准备工具链

在仓库根目录检出锁定版本的 KVerus，并获取技能入口的绝对路径。

```sh
git submodule update --init --recursive
realpath skills/unsafe-verus/SKILL.md
```

另行准备与目标项目兼容的 Verus 工具链。用 `verus --version` 确认版本。若可执行文件不在 `PATH` 中，调用技能时用 `verus_path` 指定其路径。若 Verus 找不到 Z3，可将环境变量 `VERUS_Z3_PATH` 设为对应的 Z3 可执行文件路径。

### 2. 指定验证范围

在目标 Rust 项目的 Codex 会话里，用上一步得到的绝对路径替换示例路径。

```text
请使用 /path/to/unsafe-verus/skills/unsafe-verus/SKILL.md 验证 src/lib.rs 中的 lookup 及其相关调用链。
```

如果 Codex 已能识别该技能，也可以直接调用。

```text
$unsafe-verus target=src/lib.rs verus_path=/opt/verus/verus
```

`target` 可以是 crate、模块、文件或函数。KVerus 默认位于 `third_party/KVerus`，也可用 `kverus_path` 指定。详见[参数说明](skills/unsafe-verus/README.md)。

### 3. 阅读验证报告

报告按安全条件列出源码位置、调用路径、编译配置和证据，并区分 **Verus 已验证**、**仅核查源码**、**依赖受信契约** 和 **尚未验证**。如果只验证了抽取出的模型，报告会说明该模型证明了什么，以及哪些条件仍需在原程序中确认。
