# 普通注释已明确规定空闲槽的归属

在 Asterinas 中，每个 Slab 由一个物理页支撑。[`SlabMeta::free_list` 的字段注释](https://github.com/asterinas/asterinas/blob/23944c2c50865c8b4c08817642553466ed16c84c/ostd/src/mm/heap/slab.rs#L29-L35)直接写出了约束。

> Slots not inside the slab should not be in the list.

**要验证的性质**是空闲链上的每个槽始终属于当前 Slab。例如，页 A 的空闲链只能包含页 A 的槽。

**原审计为什么漏检？** 当时检查了新建槽的地址范围、对齐和链表读写，但没有检查元数据变化后，链上的槽是否仍属于原来的页。普通字段注释已给出完整规则，漏掉的是这条规则在状态变化后仍须成立。

对应 [Asterinas #4252](https://github.com/asterinas/asterinas/issues/4252)。见[注释分类](../comment-sources-40.md#L36)和[原审计记录](../unsafe-verus-vs-unsafe-rust-report.md#L129)。
