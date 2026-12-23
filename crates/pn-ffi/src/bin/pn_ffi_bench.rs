//! Executable 120 Hz flat-slab C11 marshaling latency benchmark (`SN-PREREQ-2`).
//!
//! Runs 12,000 frames (100 s at 120 Hz) with zero heap allocation inside the frame loop
//! and fails closed when p99 frame marshaling latency exceeds the 8,333 us budget.

#![deny(unsafe_code)]
#![deny(clippy::unwrap_used)]
#![deny(clippy::expect_used)]

use std::time::Instant;

use pn_ffi::wave2;

const FRAME_COUNT: usize = 12_000;
const OPS_PER_FRAME: u32 = 64;
const SLAB_CAPACITY_BYTES: u32 = 1024 * 1024;
const BUDGET_120HZ_NS: u64 = 8_333_000;

fn main() {
    let mut table = wave2::slab_table_init(1024);
    let mut arena = wave2::slab_arena_init(1, SLAB_CAPACITY_BYTES);
    let mut samples_ns = Vec::with_capacity(FRAME_COUNT);
    let mut checksum_sink = 0u64;

    for frame in 0..FRAME_COUNT {
        let start = Instant::now();
        let alloc_res = wave2::slab_table_alloc(table, 1, 0);
        if alloc_res.status != 0 {
            table = wave2::slab_table_reset_epoch(alloc_res.state);
        } else {
            table = alloc_res.state;
            let status = wave2::slab_table_validate_handle(
                table,
                alloc_res.handle,
                alloc_res.handle.generation,
                true,
            );
            if status != 0 {
                eprintln!("pn-ffi-bench error: handle validation failed at frame {frame}");
                std::process::exit(1);
            }
            let free_res =
                wave2::slab_table_free(table, alloc_res.handle, alloc_res.handle.generation, true);
            table = free_res.state;
        }

        let mut op = 0u32;
        while op < OPS_PER_FRAME {
            let align = match op & 3 {
                0 => 16,
                1 => 8,
                2 => 32,
                _ => 64,
            };
            let res = wave2::slab_arena_alloc_aligned(arena, 48, align);
            if res.status != 0 {
                eprintln!("pn-ffi-bench error: slab alloc failed at frame {frame}, op {op}");
                std::process::exit(1);
            }
            arena = res.cursor;
            let slice = res.region.to_slice();
            checksum_sink ^= u64::from(slice.offset);
            op += 1;
        }

        let batch = wave2::slab_marshal_frame_batch(
            frame as u64,
            OPS_PER_FRAME,
            1,
            arena.cursor_bytes,
            (table.epoch & 0xFFFF_FFFF) as u32,
        );
        checksum_sink ^= batch.fnv1a64;
        arena = wave2::slab_arena_reset(arena);

        let elapsed = start.elapsed().as_nanos();
        samples_ns.push(elapsed.min(u128::from(u64::MAX)) as u64);
    }

    samples_ns.sort_unstable();
    let total_ns: u128 = samples_ns.iter().map(|&v| u128::from(v)).sum();
    let mean_ns = (total_ns / FRAME_COUNT as u128) as u64;
    let p50_ns = samples_ns.get(FRAME_COUNT / 2).copied().unwrap_or(0);
    let p99_idx = (FRAME_COUNT * 99) / 100;
    let p99_ns = samples_ns.get(p99_idx).copied().unwrap_or(0);
    let max_ns = samples_ns.last().copied().unwrap_or(0);
    let passed = p99_ns < BUDGET_120HZ_NS;

    println!(
        "{{\"frames\":{FRAME_COUNT},\"ops_per_frame\":{OPS_PER_FRAME},\"peak_slab_bytes\":{},\"mean_ns\":{mean_ns},\"p50_ns\":{p50_ns},\"p99_ns\":{p99_ns},\"max_ns\":{max_ns},\"budget_120hz_ns\":{BUDGET_120HZ_NS},\"checksum\":\"0x{checksum_sink:016x}\",\"passed\":{passed}}}",
        arena.peak_bytes
    );

    if !passed {
        eprintln!(
            "pn-ffi-bench error: p99 ({p99_ns} ns) exceeded 120 Hz budget ({BUDGET_120HZ_NS} ns)"
        );
        std::process::exit(1);
    }
}
