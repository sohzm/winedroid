use std::collections::{HashMap, HashSet};

use crate::dex3oat::graph::{BlockId, Graph};
use crate::dex3oat::ssa::reverse_post_order;
use crate::dex3oat::wir::WirOp;

// cite: art nodes.h#ReferenceTypeInfo, IsExact
pub type Facts = HashMap<u16, u32>;

// cite: art reference_type_propagation.cc#VisitNewInstance, VisitNewArray, VisitCheckCast, VisitLoadString, VisitBasicBlock
fn transfer_with_oracle(
    op: &WirOp,
    facts: &mut Facts,
    non_null: &mut HashSet<u16>,
    is_final_type: &dyn Fn(u32) -> bool,
    string_type_index: Option<u32>,
) {
    match op {
        WirOp::NewInstance { dst, type_index }
        | WirOp::NewArray {
            dst, type_index, ..
        } => {
            facts.insert(*dst, *type_index);
            non_null.insert(*dst);
        }
        WirOp::ConstString { dst, .. } => {
            non_null.insert(*dst);
            if let Some(ty) = string_type_index {
                facts.insert(*dst, ty);
            } else {
                facts.remove(dst);
            }
        }
        WirOp::CheckCast { reg, type_index } => {
            if non_null.contains(reg) && is_final_type(*type_index) {
                facts.insert(*reg, *type_index);
            }
        }
        WirOp::Move { dst, src, .. } => {
            match facts.get(src).copied() {
                Some(ty) => {
                    facts.insert(*dst, ty);
                }
                None => {
                    facts.remove(dst);
                }
            }
            if non_null.contains(src) {
                non_null.insert(*dst);
            } else {
                non_null.remove(dst);
            }
        }
        other => {
            if let Some(dst) = other.defined_register() {
                facts.remove(&dst);
                non_null.remove(&dst);
            }
        }
    }
}

// cite: art reference_type_propagation.cc#MergeTypes
fn meet(into: &mut Facts, other: &Facts) {
    into.retain(|reg, ty| other.get(reg) == Some(ty));
}

fn meet_non_null(into: &mut HashSet<u16>, other: &HashSet<u16>) {
    into.retain(|reg| other.contains(reg));
}

// cite: art reference_type_propagation.cc#Run
pub fn exact_types(graph: &Graph) -> Vec<Facts> {
    exact_types_with_seeds(graph, &HashMap::new(), &HashSet::new(), &|_| false, None)
}

// cite: art reference_type_propagation.cc#Run, VisitNewInstance, VisitCheckCast
fn exact_and_non_null_with_seeds(
    graph: &Graph,
    entry_seeds: &Facts,
    entry_non_null: &HashSet<u16>,
    is_final_type: &dyn Fn(u32) -> bool,
    string_type_index: Option<u32>,
) -> (Vec<Facts>, Vec<HashSet<u16>>) {
    let n = graph.blocks.len();
    let rpo = reverse_post_order(graph);
    let mut entry: Vec<Facts> = vec![HashMap::new(); n];
    let mut exit: Vec<Facts> = vec![HashMap::new(); n];
    let mut entry_nn: Vec<HashSet<u16>> = vec![HashSet::new(); n];
    let mut exit_nn: Vec<HashSet<u16>> = vec![HashSet::new(); n];
    let mut changed = true;
    while changed {
        changed = false;
        for &block_id in &rpo {
            let block = &graph.blocks[block_id];
            let (incoming, incoming_nn) =
                if block_id == graph.entry && block.predecessors.is_empty() {
                    (entry_seeds.clone(), entry_non_null.clone())
                } else {
                    let mut acc: Option<Facts> = None;
                    let mut acc_nn: Option<HashSet<u16>> = None;
                    for &pred in &block.predecessors {
                        match &mut acc {
                            None => acc = Some(exit[pred].clone()),
                            Some(f) => meet(f, &exit[pred]),
                        }
                        match &mut acc_nn {
                            None => acc_nn = Some(exit_nn[pred].clone()),
                            Some(nn) => meet_non_null(nn, &exit_nn[pred]),
                        }
                    }
                    (acc.unwrap_or_default(), acc_nn.unwrap_or_default())
                };
            let mut facts = incoming.clone();
            let mut nn = incoming_nn.clone();
            for instr in &block.instructions {
                transfer_with_oracle(
                    &instr.op,
                    &mut facts,
                    &mut nn,
                    is_final_type,
                    string_type_index,
                );
            }
            if entry[block_id] != incoming
                || exit[block_id] != facts
                || entry_nn[block_id] != incoming_nn
                || exit_nn[block_id] != nn
            {
                entry[block_id] = incoming;
                exit[block_id] = facts;
                entry_nn[block_id] = incoming_nn;
                exit_nn[block_id] = nn;
                changed = true;
            }
        }
    }
    (entry, entry_nn)
}

// cite: art reference_type_propagation.cc#Run, VisitNewInstance, VisitCheckCast
pub fn exact_types_with_seeds(
    graph: &Graph,
    entry_seeds: &Facts,
    entry_non_null: &HashSet<u16>,
    is_final_type: &dyn Fn(u32) -> bool,
    string_type_index: Option<u32>,
) -> Vec<Facts> {
    exact_and_non_null_with_seeds(
        graph,
        entry_seeds,
        entry_non_null,
        is_final_type,
        string_type_index,
    )
    .0
}

// cite: art reference_type_propagation.cc#VisitInvoke
// cite: art nodes.h#IsExact
pub fn devirtualizable_receivers(graph: &Graph) -> Vec<(BlockId, usize, u32)> {
    devirtualizable_receivers_with_seeds(graph, &HashMap::new(), &HashSet::new(), &|_| false, None)
}

// cite: art reference_type_propagation.cc#VisitInvoke
// cite: art nodes.h#IsExact
pub fn devirtualizable_receivers_with_seeds(
    graph: &Graph,
    entry_seeds: &Facts,
    entry_non_null: &HashSet<u16>,
    is_final_type: &dyn Fn(u32) -> bool,
    string_type_index: Option<u32>,
) -> Vec<(BlockId, usize, u32)> {
    let (entry, entry_nn) = exact_and_non_null_with_seeds(
        graph,
        entry_seeds,
        entry_non_null,
        is_final_type,
        string_type_index,
    );
    let mut candidates = Vec::new();
    for block in &graph.blocks {
        let mut facts = entry[block.id].clone();
        let mut nn = entry_nn[block.id].clone();
        for (index, instr) in block.instructions.iter().enumerate() {
            if let WirOp::Invoke {
                dex_kind:
                    crate::dex3oat::wir::InvokeKind::Virtual
                    | crate::dex3oat::wir::InvokeKind::Interface,
                args,
                ..
            } = &instr.op
            {
                if let Some(receiver) = args.first() {
                    if let Some(ty) = facts.get(receiver).copied() {
                        candidates.push((block.id, index, ty));
                    }
                }
            }
            transfer_with_oracle(
                &instr.op,
                &mut facts,
                &mut nn,
                is_final_type,
                string_type_index,
            );
        }
    }
    candidates
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dex3oat::graph::build;
    use crate::dex3oat::reg_type::RegType;
    use crate::dex3oat::wir::{CallKind, IfCmp};

    #[test]
    fn new_instance_gives_an_exact_receiver_at_the_call() {
        let wir = vec![
            (
                0,
                WirOp::NewInstance {
                    dst: 0,
                    type_index: 42,
                },
            ),
            (
                1,
                WirOp::Invoke {
                    kind: CallKind::FrameworkBoundary,
                    dex_kind: crate::dex3oat::wir::InvokeKind::Virtual,
                    method_index: 7,
                    args: vec![0],
                },
            ),
            (2, WirOp::ReturnVoid),
        ];
        let g = build(&wir, 1).expect("builds");
        let candidates = devirtualizable_receivers(&g);
        assert_eq!(candidates, vec![(0, 1, 42)]);
    }

    #[test]
    fn a_parameter_receiver_is_not_exact() {
        let wir = vec![
            (
                0,
                WirOp::Invoke {
                    kind: CallKind::FrameworkBoundary,
                    dex_kind: crate::dex3oat::wir::InvokeKind::Virtual,
                    method_index: 7,
                    args: vec![0],
                },
            ),
            (1, WirOp::ReturnVoid),
        ];
        let g = build(&wir, 1).expect("builds");
        assert!(devirtualizable_receivers(&g).is_empty());
    }

    #[test]
    fn types_that_differ_across_a_merge_are_not_exact() {
        let wir = vec![
            (
                0,
                WirOp::IfZero {
                    a: 1,
                    cmp: IfCmp::Ne,
                    target: 4,
                },
            ),
            (
                2,
                WirOp::NewInstance {
                    dst: 0,
                    type_index: 10,
                },
            ),
            (3, WirOp::Goto { target: 6 }),
            (
                4,
                WirOp::NewInstance {
                    dst: 0,
                    type_index: 20,
                },
            ),
            (
                6,
                WirOp::Invoke {
                    kind: CallKind::FrameworkBoundary,
                    dex_kind: crate::dex3oat::wir::InvokeKind::Virtual,
                    method_index: 7,
                    args: vec![0],
                },
            ),
            (7, WirOp::ReturnVoid),
        ];
        let g = build(&wir, 2).expect("builds");
        assert!(
            devirtualizable_receivers(&g).is_empty(),
            "v0 is type 10 or 20 depending on the branch -- not exact at the merge"
        );
    }

    #[test]
    fn same_type_on_both_arms_stays_exact() {
        let wir = vec![
            (
                0,
                WirOp::IfZero {
                    a: 1,
                    cmp: IfCmp::Ne,
                    target: 4,
                },
            ),
            (
                2,
                WirOp::NewInstance {
                    dst: 0,
                    type_index: 10,
                },
            ),
            (3, WirOp::Goto { target: 6 }),
            (
                4,
                WirOp::NewInstance {
                    dst: 0,
                    type_index: 10,
                },
            ),
            (
                6,
                WirOp::Invoke {
                    kind: CallKind::FrameworkBoundary,
                    dex_kind: crate::dex3oat::wir::InvokeKind::Virtual,
                    method_index: 7,
                    args: vec![0],
                },
            ),
            (
                7,
                WirOp::Return {
                    src: 0,
                    ty: RegType::Reference,
                },
            ),
        ];
        let g = build(&wir, 2).expect("builds");
        assert_eq!(devirtualizable_receivers(&g), vec![(3, 0, 10)]);
    }

    #[test]
    fn direct_and_static_invokes_are_not_devirtualized() {
        // cite: art reference_type_propagation.cc#VisitInvoke
        let wir = vec![
            (
                0,
                WirOp::NewInstance {
                    dst: 0,
                    type_index: 42,
                },
            ),
            (
                1,
                WirOp::Invoke {
                    kind: CallKind::FrameworkBoundary,
                    dex_kind: crate::dex3oat::wir::InvokeKind::Direct,
                    method_index: 7,
                    args: vec![0],
                },
            ),
            (
                2,
                WirOp::Invoke {
                    kind: CallKind::FrameworkBoundary,
                    dex_kind: crate::dex3oat::wir::InvokeKind::Static,
                    method_index: 8,
                    args: vec![0],
                },
            ),
            (3, WirOp::ReturnVoid),
        ];
        let g = build(&wir, 1).expect("builds");
        assert!(devirtualizable_receivers(&g).is_empty());
    }

    // cite: art reference_type_propagation.cc#VisitNewArray, VisitLoadString, VisitCheckCast
    #[test]
    fn seeds_final_this_new_array_const_string_and_final_check_cast() {
        let wir = vec![
            (
                0,
                WirOp::Invoke {
                    kind: CallKind::FrameworkBoundary,
                    dex_kind: crate::dex3oat::wir::InvokeKind::Virtual,
                    method_index: 1,
                    args: vec![0],
                },
            ),
            (
                1,
                WirOp::NewArray {
                    dst: 1,
                    size: 2,
                    type_index: 11,
                    component: crate::dex3oat::reg_type::RegType::Int32,
                },
            ),
            (
                2,
                WirOp::Invoke {
                    kind: CallKind::FrameworkBoundary,
                    dex_kind: crate::dex3oat::wir::InvokeKind::Virtual,
                    method_index: 2,
                    args: vec![1],
                },
            ),
            (
                3,
                WirOp::ConstString {
                    dst: 3,
                    string_index: 0,
                },
            ),
            (
                4,
                WirOp::Invoke {
                    kind: CallKind::FrameworkBoundary,
                    dex_kind: crate::dex3oat::wir::InvokeKind::Virtual,
                    method_index: 3,
                    args: vec![3],
                },
            ),
            (
                5,
                WirOp::CheckCast {
                    reg: 0,
                    type_index: 99,
                },
            ),
            (
                6,
                WirOp::Invoke {
                    kind: CallKind::FrameworkBoundary,
                    dex_kind: crate::dex3oat::wir::InvokeKind::Virtual,
                    method_index: 4,
                    args: vec![0],
                },
            ),
            (7, WirOp::ReturnVoid),
        ];
        let g = build(&wir, 4).expect("builds");
        let mut entry_seeds = Facts::new();
        entry_seeds.insert(0, 50);
        let mut entry_nn = HashSet::new();
        entry_nn.insert(0);
        let candidates = devirtualizable_receivers_with_seeds(
            &g,
            &entry_seeds,
            &entry_nn,
            &|ty| ty == 99,
            Some(77),
        );
        assert_eq!(
            candidates,
            vec![(0, 0, 50), (0, 2, 11), (0, 4, 77), (0, 6, 99)]
        );
    }
}
