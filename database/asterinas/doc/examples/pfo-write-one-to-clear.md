# 注释解释了 PFO 的含义，未说明如何清除

Asterinas 的 [`FaultStatus::PFO` 字段注释](https://github.com/asterinas/asterinas/blob/23944c2c50865c8b4c08817642553466ed16c84c/ostd/src/arch/x86/iommu/fault.rs#L219-L221)说明，PFO 置位表示故障记录寄存器溢出。

> Primary Fault Overflow, indicates overflow of the fault recording registers.

**源码注释中缺少的是写入规则。** [Intel VT-d 5.0 的故障状态寄存器表（PDF 第 272 页）](https://cdrdv2-public.intel.com/831418/vt-directed-io-spec.pdf#page=272)将 PFO 标为 `RW1CS`。根据[该访问类型的定义（PDF 第 237 页）](https://cdrdv2-public.intel.com/831418/vt-directed-io-spec.pdf#page=237)，向这一位写 1 才能清除标志，写 0 则保持原状态。

**原审计为什么漏检？** 当时只检查了寄存器的位置。即使地址正确，也无法从字段含义推导出硬件如何响应写入。要验证清除操作，还要根据设备规范检查写入值对 PFO 状态的影响。

对应 Asterinas #3920 子项 76、87、108。见[注释分类](../comment-sources-40.md#L73)和[原审计记录](../unsafe-verus-vs-unsafe-rust-report.md#L148)。
