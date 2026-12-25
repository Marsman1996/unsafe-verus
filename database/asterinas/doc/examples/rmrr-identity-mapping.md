# 注释要求映射保留区，却没有写明地址必须相等

固件通过 RMRR（保留内存区域报告）告诉操作系统哪些设备需要访问哪些保留区。Asterinas 的[结构体文档](https://github.com/asterinas/asterinas/blob/23944c2c50865c8b4c08817642553466ed16c84c/ostd/src/arch/x86/kernel/acpi/remapping.rs#L44-L48)说明了这层关系，[建表处的 TODO](https://github.com/asterinas/asterinas/blob/23944c2c50865c8b4c08817642553466ed16c84c/ostd/src/arch/x86/iommu/dma_remapping/mod.rs#L141-L144)还明确要求映射这些区域。

> These regions must be mapped for the hardware or firmware to function properly.

**缺少的条件是恒等映射。** 注释引用的 [Intel VT-d 5.0 §3.16（PDF 第 58 页）](https://cdrdv2-public.intel.com/831418/vt-directed-io-spec.pdf#page=58)说明，为兼容这类保留内存的既有用途，启用 DMA 重映射时，应为指定设备建立可读写的恒等映射。也就是说，对保留区内的地址 `A`，设备访问 `A` 时应得到物理地址 `A`。

**原审计为什么漏检？** 当时检查了固件表能否读取、DMA 页是否有效，却没有逐个设备核对保留区内地址转换前后是否相等。注释提供了映射目标，具体的地址关系要从它引用的规范中补全。

对应 Asterinas #3920 子项 78、89、111。见[注释分类](../comment-sources-40.md#L59)和[原审计记录](../unsafe-verus-vs-unsafe-rust-report.md#L149)。
