---
name: unsafe-verus
description: 使用 KVerus 为 Rust 的 unsafe 函数、含 unsafe 操作的安全封装及其相关调用链做定向 Verus 验证。适用于只需证明防止未定义行为（UB）所必需的条件，希望缩短验证时间的任务。
---

# 定向验证 unsafe Rust

以用户给出的 crate、模块或函数和实际编译配置为范围。每个选中的函数和规格都应能回答同一个问题：它为哪一处 unsafe 操作的哪条安全前提提供证据？

## 调用参数

```text
$unsafe-verus target=src/lib.rs verus_path=/opt/verus/verus
$unsafe-verus target=src/lib.rs verus_path=/opt/verus/verus kverus_path=../KVerus
```

- `target` 指定待验证的 crate、模块、文件或函数。
- `verus_path` 指定 Verus 可执行文件。省略时沿用项目配置的 Verus，独立运行时从 `PATH` 查找 `verus`。
- `kverus_path` 指定包含 `skills/` 的 KVerus 仓库根目录。省略时使用本仓库根目录下的 `third_party/KVerus`（相对于本 `SKILL.md` 所在目录为 `../../third_party/KVerus`）。

显式传入的相对路径以调用时的工作目录为基准。进入目标 crate 前，先将工具路径解析为绝对路径。显式指定的路径不可用时，指出具体路径并报告错误。

## 从操作确定调用链

1. 在生效的模块中定位 `unsafe fn`、safe 函数中的 unsafe 操作和对 unsafe API 的调用。可用 `rg -n '\bunsafe\b' -g '*.rs'` 找线索，再按 Rust 名称解析确认方法、trait 实现和相关宏展开。记录 target、features、cfg，以及无法解析的调用边。
2. 对每个操作，按对应 Rust 或库 API 的安全契约列出在该点必须成立的条件。例如 `xs.get_unchecked(i)` 需要 `i < xs.len()`；原始指针读还可能需要分配存活、对齐、访问权限和已初始化的有效值。注明每条条件来自哪里、由谁建立、需要保持到何时。
3. 向调用者回溯，直到每条条件由可验证的检查、类型保证、已证明的不变量或对外 unsafe API 明示的调用者义务闭合。对范围内每个相关调用点检查实参。公开 safe API 必须接受类型允许的输入；不能给它追加调用者没有义务满足的前提。回调、trait 分派和递归边同样按其可达契约处理。
4. 仅向下纳入产生、维持或可能破坏上述条件的被调函数。例如计算访问偏移的 helper 需要证明界限，同一路径上只格式化输出的 helper 通常可以跳过。如果证据依赖链外的状态写入，标记该不变量的来源和未证部分，保留条件性结论。没有相关目标时报告空集并结束。

## 裁剪规格

在验证副本或本次新增的规格中，为每个 `requires`、`ensures`、循环不变量或引理标出它服务的操作。去掉无法对应到安全义务的功能正确性、排序、精确返回值、一般无 panic 和性能性质。若一条结果性质决定后续指针范围，或展开清理会影响初始化与析构，则保留相应的最弱充分事实。保留验证器需要的辅助条件，区分工具要求与 UB 结论。保留原程序的可执行语义、运行时检查及项目原有的验证入口。

例如 safe 包装函数先检查 `i < xs.len()` 再调用 unsafe 取值函数时，只需证明该检查在调用点成立，并验证取值函数的前提足以覆盖底层操作。无需给返回的元素写值相等规格。

## 调用 KVerus 和 Verus

- 对普通 Rust，按需读取解析后的 KVerus 根目录内的 `skills/kverus-migrate/SKILL.md`、`skills/kverus-spec/SKILL.md` 和 `skills/kverus-fix/SKILL.md`，将目标函数、操作位置、保留的义务与定向验证命令作为输入。已有 Verus 注解的代码可直接检查和修复。按需查阅同目录树下的 `kverus-common/references/`。跳过面向整目录的流水线和规格评分。
- 将解析后的 Verus 可执行文件路径记为 `verus_bin`。独立库文件的 crate 根函数可运行 `"$verus_bin" src/lib.rs --crate-type lib --verify-root --verify-function lookup`。嵌套函数使用 `--verify-module 模块路径 --verify-function 函数名`。Cargo 项目沿用原 package、features、target 和依赖配置，通过项目入口向 Verus 转发过滤器；给定 `verus_path` 时，确保该入口使用所选的 Verus 工具链。确认过滤器唯一匹配预期函数。crate 仍可能需要整体解析和类型检查。
- 从被调函数到调用者，逐个运行选中的函数以及新依赖的证明引理。函数过滤器允许调用者使用尚未验证的契约，因而一次调用者通过不能代替整条链。递归组检查全部成员。修复时先重跑受影响的函数，契约变化后复查依赖它的调用者。
- 使用与真实操作相符的 vstd 规格或 tracked 权限。对 FFI、缺少模型的原语或不支持的别名语义，记录依赖的外部契约及未覆盖条件。禁止用 `assume`、`admit`、无依据的外部规格或跳过目标函数体来消除待证义务。

按操作报告源码位置、相关函数、UB 条件、实际命令和结果。分别注明 Verus 已证明的义务、依赖的受信契约以及失败或未建模的部分。过滤器零匹配、工具失败及未运行的目标均列为未验证。结论限定在所列配置和调用链。
