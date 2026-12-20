# Rust 未定义行为（UB）核对表

本表按 [Rust Reference 1.100.1](https://doc.rust-lang.org/1.100.1/reference/behavior-considered-undefined.html#r-undefined) 的 `undefined` 章及其规则编号整理。官方清单并不穷尽所有 UB。遇到版本差异时，以目标工具链的规则和 API 文档为准。

- `undefined.intro`　在 `unsafe fn` 和 `unsafe` 块内同样要避免 UB。
- `undefined.soundness`　检查所有合法的 safe 调用方式，包括调用者可选择的输入、实现和调用顺序。

## 11 类未定义行为

| 类别 | 核对要点 | 规则编号 |
| --- | --- | --- |
| 数据竞争 | 不同线程访问同一内存且至少一方写入时，检查是否存在缺少同步的冲突访问，包括原子与非原子访问混用。 | `undefined.race` |
| 指针访问 | 读写前核对整个访问区间是否仍在有效分配内，以及解引用所需的对齐。 | `undefined.pointer-access` |
| 位置投影 | 计算字段、元组元素、数组或切片元素的地址时，检查偏移本身是否满足指针运算的边界要求。 | `undefined.place-projection` |
| 别名 | 活跃的 `&T` 保护所指数据免受修改，`UnsafeCell` 内部除外。活跃的 `&mut T` 要求独占访问，`Box<T>` 有类似约束。检查嵌套字段、再借用、传参与返回。精确的别名和存活期规则仍在完善。 | `undefined.alias` |
| 不可变字节 | 检查常量提升、静态初始化中延长生命周期的借用、不可变绑定及共享引用可达的字节。按适用范围区分 `UnsafeCell` 内部。写回原值也算修改。 | `undefined.immutable` |
| 编译器内建函数 | 按实际调用的 intrinsic 逐项核对其安全前提。 | `undefined.intrinsic` |
| 目标特性 | 执行路径必须具备编译时要求的 CPU 特性，平台明文保证缺少该特性仍可安全执行时除外。 | `undefined.target-feature` |
| 调用与栈展开 | 核对调用端与被调函数的 ABI，确保栈展开不会越过禁止展开的栈帧。 | `undefined.call` |
| 无效值 | 赋值、读出、传参或返回时即须满足类型有效性，见下文。 | `undefined.invalid` |
| 内联汇编 | 对照汇编规则检查操作数、寄存器、内存副作用、栈和控制流与声明是否一致。 | `undefined.asm` |
| 运行时约束 | 跨语言控制流也要考虑 Rust 的析构与栈约定。例如检查 `longjmp` 是否绕过 Rust 栈帧中应执行的析构。FFI 两侧的 UB 都会影响整个程序。 | `undefined.runtime` |

## 指针覆盖的字节（[`undefined.pointed-to`](https://doc.rust-lang.org/1.100.1/reference/behavior-considered-undefined.html#r-undefined.pointed-to)）

用指针地址和所指值的动态大小确定字节区间。对动态大小类型，按 `size_of_val` 的语义计算，包含固定前缀。

## 未对齐的位置（[`undefined.misaligned`](https://doc.rust-lang.org/1.100.1/reference/behavior-considered-undefined.html#r-undefined.misaligned)）

- `undefined.misaligned.ptr`　展开隐式解引用。以最后一次解引用的指针目标类型判断位置的对齐要求。更早的每次指针加载也各有对齐要求。
- `undefined.misaligned.load-store`　区分计算位置和实际加载或存储。通过未对齐的解引用直接读写会触发 UB。
- `undefined.misaligned.raw`　允许对这种位置使用 `&raw const` 或 `&raw mut` 取得原始指针。
- `undefined.misaligned.reference`　构造 `&` 或 `&mut` 时，地址必须满足被引用字段类型的对齐要求，即使还没有读写。
- `undefined.misaligned.packed`　对 `repr(packed)` 中可能未对齐的字段直接借用会被编译器拒绝。

## 悬垂指针（[`undefined.dangling`](https://doc.rust-lang.org/1.100.1/reference/behavior-considered-undefined.html#r-undefined.dangling)）

- `undefined.dangling.def`　非空字节区间必须全部位于同一块仍存活的分配内。动态大小不能超过 `isize::MAX`。零字节区间即使位于空地址也不算悬垂，仍需核对引用和 API 的非空、对齐要求。

## 类型有效性（[`undefined.validity`](https://doc.rust-lang.org/1.100.1/reference/behavior-considered-undefined.html#r-undefined.validity)）

- `undefined.validity.def`　按产生值时的目标类型判断。产生无效值的那一步就会触发 UB。
- `undefined.validity.bool`　`bool` 的表示只能是 0 或 1。
- `undefined.validity.fn-pointer`　函数指针必须非空。
- `undefined.validity.char`　`char` 必须是 Unicode 标量值，最大为 `0x10FFFF`，排除 `0xD800..=0xDFFF`。
- `undefined.validity.never`　不能产生 `!` 类型的值。
- `undefined.validity.scalar`　整数、浮点数和原始指针值必须已初始化。
- `undefined.validity.str`　本条按 `[u8]` 检查 `str` 的字节是否已初始化。另行核对具体字符串 API 的 UTF-8 约定。
- `undefined.validity.enum`　判别值必须对应合法变体，该变体的每个字段均须有效。
- `undefined.validity.struct`　结构体、元组和数组按字段或元素的实际类型逐个检查。
- `undefined.validity.union`　`union` 的完整规则尚未确定。纯 safe 代码可构造的值有效。含零大小字段时，任意表示作为该联合体的值均有效。读取字段时另查字段类型。
- `undefined.validity.reference-box`　引用和 `Box<T>` 必须非空、对齐且不悬垂。按元数据确定实际类型并核对所指值的有效性，后一项的精确要求仍有争议。
- `undefined.validity.wide`　宽指针元数据须匹配动态尾部。切片和 `str` 的长度须为有效 `usize`，`dyn Trait` 须匹配编译器生成的虚表，原始指针的虚表要求仍有争议。宽引用和 `Box<T>` 所指值的总大小含固定前缀，不得超过 `isize::MAX`。
- `undefined.validity.valid-range`　检查类型额外限定的取值范围，如 `NonZero<T>` 和 `NonNull<T>`。
- `undefined.validity.const-provenance`　常量求值时，数值、布尔、字符、判别值和切片长度不能携带指针来源信息（provenance）。指针数据若携带来源信息，所有字节须按原顺序来自同一指针。
- `undefined.validity.undef`　区分填充字节、联合体存储和已产生的类型化值。允许存储未初始化字节不代表可以把它们读成要求初始化的值。
