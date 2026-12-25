# Verus 对语言特性的支持限制

在 [Asterinas #3901](https://github.com/asterinas/asterinas/issues/3901) 的复核中，需要判断 LoongArch 启动时保存的命令行字符串能否在整个静态借用期间保持有效。

**直接验证停在函数属性上。** 当时的 Verus 处理 [`loongarch_boot`](https://github.com/asterinas/asterinas/blob/23944c2c50865c8b4c08817642553466ed16c84c/ostd/src/arch/loongarch/boot/mod.rs#L153) 时，因不支持 `no_mangle` 属性而停止。[原始诊断](../../ostd/caller-recheck/native.tsv#L5)如下。

> Verus does not currently support the `no_mangle` attribute, which is unsafe

**局部模型验证了什么？** 两段内存的起始地址、长度和初始映射状态可以完全相同，其中一段持续有效，另一段仅在启动时有效。[`same_descriptor_different_lifetimes`](../../ostd/proofs/boot_slice_contract.rs#L26-L38) 证明了这两种情况都符合相同的初始描述，结果为 [`1 verified, 0 errors`](../../ostd/caller-recheck/models.tsv#L27)。

**还缺什么证据？** 要判断实际属于哪种情况，仍需核对加载器的内存布局、保留区是否覆盖命令行，以及后续分配期间这段内存是否持续有效。见[调用链复核记录](../caller-recheck.md#L21)。
