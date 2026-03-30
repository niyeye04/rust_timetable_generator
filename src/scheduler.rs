// scheduler.rs — The evolutionary algorithm that builds the timetable
//
// PHASE 1: (1+1) Evolution Strategy
//   - Randomly place all classes
//   - Repeatedly mutate the worst-offending class
//   - Keep change if it reduces hard constraint violations
//   - Stop when hard cost = 0
//
// PHASE 2: Simulated Annealing
//   - Fine-tune the valid schedule
//   - Reduce soft constraint costs (idle gaps, class ordering)
//   - Occasionally accept slightly worse moves to escape local minima

use rand::prelude::*;          // brings Rng + random_range into scope for rand 0.10
use rand::seq::IndexedRandom; // for .choose() on slices

use crate::constraints::{hard_cost, soft_cost};
use crate::types::{Class, Program, Room, SLOTS_PER_DAY, Schedule, ScheduledEntry};

// ─────────────────────────────────────────────
//  INITIAL SCHEDULE
// ─────────────────────────────────────────────

/// Build a starting schedule by randomly placing every class.
/// This will likely have conflicts — Phase 1 fixes them.
pub fn random_initial_schedule(classes: &[Class], _rooms: &[Room]) -> Schedule {
    let mut rng = rand::rng();
    let mut entries = Vec::new();

    for class in classes {
        let room_id = *class
            .allowed_room_ids
            .choose(&mut rng)
            .expect("Class has no allowed rooms");

        // Ensure class doesn't bleed past end of day
        let max_start_in_day = SLOTS_PER_DAY.saturating_sub(class.duration_slots);
        let day = rng.random_range(0..5u16);
        let slot_in_day = rng.random_range(0..=max_start_in_day);

        entries.push(ScheduledEntry {
            class_id: class.id,
            room_id,
            start_slot: day * SLOTS_PER_DAY + slot_in_day,
        });
    }

    Schedule { entries }
}

/// Move one entry to a new random (day, slot, room).
fn mutate_entry(entry: &mut ScheduledEntry, class: &Class, rng: &mut impl Rng) {
    let room_id = *class.allowed_room_ids.choose(rng).unwrap();
    let max_start_in_day = SLOTS_PER_DAY.saturating_sub(class.duration_slots);
    let day = rng.random_range(0..5u16);
    let slot_in_day = rng.random_range(0..=max_start_in_day);

    entry.room_id = room_id;
    entry.start_slot = day * SLOTS_PER_DAY + slot_in_day;
}

// ─────────────────────────────────────────────
//  PHASE 1 — Fix hard constraints
// ─────────────────────────────────────────────

pub fn phase1_fix_hard_constraints(
    initial: Schedule,
    classes: &[Class],
    _rooms: &[Room],
    max_iterations: u32,
    max_stagnation: u32,
) -> Schedule {
    let mut rng = rand::rng();
    let mut current = initial;
    let mut current_cost = hard_cost(&current, classes);
    let mut stagnation = 0u32;

    println!("Phase 1 start — hard cost: {}", current_cost);

    for iteration in 0..max_iterations {
        if current_cost == 0 {
            println!("Phase 1 complete at iteration {} ✓", iteration);
            break;
        }

        // Clone, mutate one random entry, evaluate
        let mut candidate = current.clone();
        let idx = rng.random_range(0..candidate.entries.len());
        let class_id = candidate.entries[idx].class_id;
        mutate_entry(&mut candidate.entries[idx], &classes[class_id], &mut rng);

        let candidate_cost = hard_cost(&candidate, classes);

        if candidate_cost <= current_cost {
            current = candidate;
            current_cost = candidate_cost;
            stagnation = 0;
        } else {
            stagnation += 1;
        }

        // Stagnation escape: shake multiple entries at once
        if stagnation >= max_stagnation {
            println!("  Stagnation at iter {} (cost {}), shaking...", iteration, current_cost);
            for _ in 0..5 {
                let idx = rng.random_range(0..current.entries.len());
                let class_id = current.entries[idx].class_id;
                mutate_entry(&mut current.entries[idx], &classes[class_id], &mut rng);
            }
            current_cost = hard_cost(&current, classes);
            stagnation = 0;
        }

        if iteration % 500 == 0 && iteration > 0 {
            println!("  Iter {}: hard cost = {}", iteration, current_cost);
        }
    }

    println!("Phase 1 end — hard cost: {}", current_cost);
    current
}

// ─────────────────────────────────────────────
//  PHASE 2 — Simulated Annealing for soft constraints
// ─────────────────────────────────────────────

pub fn phase2_simulated_annealing(
    initial: Schedule,
    classes: &[Class],
    rooms: &[Room],
    programs: &[Program],
    iterations: u32,
    initial_temperature: f64,
    cooling_rate: f64,
) -> Schedule {
    let mut rng = rand::rng();
    let mut current = initial;
    let mut current_soft = soft_cost(&current, classes, rooms, programs);
    let mut temperature = initial_temperature;

    println!("\nPhase 2 start — soft cost: {}", current_soft);

    for iteration in 0..iterations {
        let mut candidate = current.clone();
        let idx = rng.random_range(0..candidate.entries.len());
        let class_id = candidate.entries[idx].class_id;
        mutate_entry(&mut candidate.entries[idx], &classes[class_id], &mut rng);

        // Never accept moves that break hard constraints
        if hard_cost(&candidate, classes) > 0 {
            temperature *= cooling_rate;
            continue;
        }

        let candidate_soft = soft_cost(&candidate, classes, rooms, programs);
        let delta = candidate_soft as f64 - current_soft as f64;

        // Accept if better, or probabilistically if worse (Simulated Annealing)
        // if delta < 0.0 || rng.gen::<f64>() < (-delta / temperature).exp() {
        //     current = candidate;
        //     current_soft = candidate_soft;
        // }
        if delta < 0.0 || rng.random::<f64>() < (-delta / temperature).exp() {
            current = candidate;
            current_soft = candidate_soft;
        }

        temperature *= cooling_rate;

        if iteration % 500 == 0 && iteration > 0 {
            println!("  Iter {}: soft cost = {}, temp = {:.4}", iteration, current_soft, temperature);
        }
    }

    println!("Phase 2 end — soft cost: {}", current_soft);
    current
}

// ─────────────────────────────────────────────
//  PUBLIC API
// ─────────────────────────────────────────────

pub struct SchedulerConfig {
    pub phase1_max_iterations: u32,
    pub phase1_max_stagnation: u32,
    pub phase2_iterations: u32,
    pub phase2_initial_temperature: f64,
    pub phase2_cooling_rate: f64,
}

impl Default for SchedulerConfig {
    fn default() -> Self {
        SchedulerConfig {
            phase1_max_iterations: 10_000,
            phase1_max_stagnation: 200,
            phase2_iterations: 2_500,
            phase2_initial_temperature: 0.5,
            phase2_cooling_rate: 0.995,
        }
    }
}

pub fn generate(classes: &[Class], rooms: &[Room],programs: &[Program], config: SchedulerConfig) -> Schedule {
    let initial = random_initial_schedule(classes, rooms);

    let after_phase1 = phase1_fix_hard_constraints(
        initial,
        classes,
        rooms,
        config.phase1_max_iterations,
        config.phase1_max_stagnation,
    );

    phase2_simulated_annealing(
        after_phase1,
        classes,
        rooms,
        programs,
        config.phase2_iterations,
        config.phase2_initial_temperature,
        config.phase2_cooling_rate,
    )
}