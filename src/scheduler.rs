// scheduler.rs — The evolutionary algorithm that builds the timetable
use crate::constraints::{hard_cost, soft_cost};
use crate::types::{Class, Program, Room, Schedule, ScheduledEntry, TimeConfig, Course};
use rand::prelude::*;
use rand::seq::IndexedRandom;



/// Small time shift: move the class by a few slots on the same day
fn small_time_shift(
    entry: &mut ScheduledEntry,
    class: &Class,
    config: &TimeConfig,
    rng: &mut impl Rng,
) {
    let day = entry.start_slot / config.slots_per_day;
    let slot_in_day = entry.start_slot % config.slots_per_day;

    let max_start = config.slots_per_day.saturating_sub(class.duration_slots);
    let delta = rng.random_range(-4i16..=4i16); // ±4 slots = ±2 hours max (small move)

    let new_slot_in_day = (slot_in_day as i16 + delta).clamp(0, max_start as i16) as u16;

    entry.start_slot = day * config.slots_per_day + new_slot_in_day;
}

/// Change the day while keeping similar time of day
fn change_day(entry: &mut ScheduledEntry, class: &Class, config: &TimeConfig, rng: &mut impl Rng) {
    let current_slot_in_day = entry.start_slot % config.slots_per_day;
    let new_day = rng.random_range(0..config.days as u16);

    let max_start = config.slots_per_day.saturating_sub(class.duration_slots);
    let new_slot_in_day = current_slot_in_day.min(max_start);

    entry.start_slot = new_day * config.slots_per_day + new_slot_in_day;
}

/// Change only the room, keep the same time slot
fn change_only_room(entry: &mut ScheduledEntry, class: &Class, rng: &mut impl Rng) {
    let room_id = *class.allowed_room_ids.choose(rng).unwrap();
    entry.room_id = room_id;
}

/// Full random replacement (original disruptive move) - used rarely
fn full_random_move(
    entry: &mut ScheduledEntry,
    class: &Class,
    config: &TimeConfig,
    rng: &mut impl Rng,
) {
    let room_id = *class.allowed_room_ids.choose(rng).unwrap();
    let max_start = config.slots_per_day.saturating_sub(class.duration_slots);

    let day = rng.random_range(0..config.days as u16);
    let slot_in_day = rng.random_range(0..=max_start);

    entry.room_id = room_id;
    entry.start_slot = day * config.slots_per_day + slot_in_day;
}

// / Main mutation function with mixed strategies (less disruptive)
// / Main mutation function with mixed strategies
fn mutate_entry(
    entry: &mut ScheduledEntry,
    class: &Class,
    config: &TimeConfig,
    rng: &mut impl Rng,
) {
    let r: f64 = rng.random();

    if r < 0.35 {
        small_time_shift(entry, class, config, rng); // small time move (same day)
    } else if r < 0.60 {
        change_only_room(entry, class, rng); // only change room
    } else if r < 0.80 {
        small_time_shift(entry, class, config, rng);
        change_only_room(entry, class, rng);
    } else if r < 0.92 {
        change_day(entry, class, config, rng);
    } else {
        full_random_move(entry, class, config, rng); // rare big move
    }
}

// ─────────────────────────────────────────────
// REPAIR MECHANISM
// ─────────────────────────────────────────────

/// Try multiple positions for a single entry and return the best one (simple repair)
fn repair_entry(
    schedule: &mut Schedule,
    entry_idx: usize,
    classes: &[Class],
    courses: &[Course],
    config: &TimeConfig,
    rng: &mut impl Rng,
    attempts: u32,
) -> u32 {
    let class_id = schedule.entries[entry_idx].class_id;
    let class = &classes[class_id];

    let mut best_cost = u32::MAX;
    let mut best_entry = schedule.entries[entry_idx].clone();

    for _ in 0..attempts {
        let mut candidate_entry = schedule.entries[entry_idx].clone();
        mutate_entry(&mut candidate_entry, class, config, rng);

        // Temporarily apply the candidate
        let old_entry = schedule.entries[entry_idx].clone();
        schedule.entries[entry_idx] = candidate_entry.clone();

        let cost = hard_cost(schedule, classes, courses,config);

        if cost < best_cost {
            best_cost = cost;
            best_entry = candidate_entry;
        }

        // Restore old entry for next try
        schedule.entries[entry_idx] = old_entry;
    }

    // Apply the best one found
    schedule.entries[entry_idx] = best_entry;
    best_cost
}

// ─────────────────────────────────────────────
// INITIAL SCHEDULE
// ─────────────────────────────────────────────

pub fn random_initial_schedule(classes: &[Class], config: &TimeConfig) -> Schedule {
    let mut rng = rand::rng();
    let mut entries = Vec::new();

    for class in classes {
        let room_id = *class
            .allowed_room_ids
            .choose(&mut rng)
            .expect("Class has no allowed rooms");

        let max_start = config.slots_per_day.saturating_sub(class.duration_slots);
        let day = rng.random_range(0..config.days as u16);
        let slot_in_day = rng.random_range(0..=max_start);

        entries.push(ScheduledEntry {
            class_id: class.id,
            room_id,
            start_slot: day * config.slots_per_day + slot_in_day,
        });
    }

    Schedule { entries }
}

// ─────────────────────────────────────────────
// PHASE 1 — Fix hard constraints 
// ─────────────────────────────────────────────

pub fn phase1_fix_hard_constraints(
    initial: Schedule,
    classes: &[Class],
    config: &TimeConfig,
    courses: &[Course],
    max_iterations: u32,
    max_stagnation: u32,
) -> Schedule {
    let mut rng = rand::rng();
    let mut current = initial;
    let mut current_cost = hard_cost(&current, classes, courses, config);
    let mut stagnation = 0u32;

    println!("Phase 1 started — Initial hard cost: {}", current_cost);

    for iteration in 0..max_iterations {
        if current_cost == 0 {
            println!("Phase 1 completed at iteration {} ✓", iteration);
            break;
        }

        let mut candidate = current.clone();
        let idx = rng.random_range(0..candidate.entries.len());
        // let class_id = candidate.entries[idx].class_id;

        // Mutate + Repair the entry
        let new_cost = repair_entry(&mut candidate, idx, classes, courses, config, &mut rng, 12);

        if new_cost <= current_cost {
            current = candidate;
            current_cost = new_cost;
            stagnation = 0;
        } else {
            stagnation += 1;
        }

        // Stagnation escape: shake 5 random entries with repair
        if stagnation >= max_stagnation {
            println!(
                "  Stagnation at iter {} (cost {}), shaking...",
                iteration, current_cost
            );
            for _ in 0..5 {
                let idx = rng.random_range(0..current.entries.len());
                repair_entry(&mut current, idx, classes, courses , config, &mut rng, 8);
            }
            current_cost = hard_cost(&current, classes, courses , config);
            stagnation = 0;
        }

        if iteration % 1000 == 0 && iteration > 0 {
            println!("  Iter {}: hard cost = {}", iteration, current_cost);
        }
    }

    println!("Phase 1 finished — Final hard cost: {}", current_cost);
    current
}

// ─────────────────────────────────────────────
// PHASE 2 — Simulated Annealing (with smarter mutation)
// ─────────────────────────────────────────────

pub fn phase2_simulated_annealing(
    initial: Schedule,
    classes: &[Class],
    rooms: &[Room],
    courses: &[Course],
    programs: &[Program],
    config: &TimeConfig,
    iterations: u32,
    initial_temperature: f64,
    cooling_rate: f64,
) -> Schedule {
    let mut rng = rand::rng();
    let mut current = initial;
    let mut current_soft = soft_cost(&current, classes, rooms, programs, config);
    let mut temperature = initial_temperature;

    println!("\nPhase 2 started — Initial soft cost: {}", current_soft);

    for iteration in 0..iterations {
        let mut candidate = current.clone();
        let idx = rng.random_range(0..candidate.entries.len());
        let class_id = candidate.entries[idx].class_id;

        // Use smarter mutation
        mutate_entry(
            &mut candidate.entries[idx],
            &classes[class_id],
            config,
            &mut rng,
        );

        // Reject if hard constraints are broken
        if hard_cost(&candidate, classes, courses, config) > 0 {
            temperature *= cooling_rate;
            continue;
        }

        let candidate_soft = soft_cost(&candidate, classes, rooms, programs, config);
        let delta = candidate_soft as f64 - current_soft as f64;

        if delta < 0.0 || rng.random::<f64>() < (-delta / temperature).exp() {
            current = candidate;
            current_soft = candidate_soft;
        }

        temperature *= cooling_rate;

        if iteration % 500 == 0 && iteration > 0 {
            println!(
                "  Iter {}: soft cost = {}, temp = {:.4}",
                iteration, current_soft, temperature
            );
        }
    }

    println!("Phase 2 finished — Final soft cost: {}", current_soft);
    current
}

// ─────────────────────────────────────────────
// CONFIG & PUBLIC API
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
            phase1_max_iterations: 15_000, // reduced a bit thanks to repair
            phase1_max_stagnation: 250,
            phase2_iterations: 15_000,
            phase2_initial_temperature: 100.0,
            phase2_cooling_rate: 0.9995,
        }
    }
}

/// Main entry point
pub fn generate(
    classes: &[Class],
    rooms: &[Room],
    courses: &[Course],
    programs: &[Program],
    time_config: &TimeConfig,
    scheduler_config: SchedulerConfig,
) -> Schedule {
    println!(
        "Starting timetable generation with {} classes...",
        classes.len()
    );

    let initial = random_initial_schedule(classes, time_config);

    let after_phase1 = phase1_fix_hard_constraints(
        initial,
        classes,
        time_config,
        courses,
        scheduler_config.phase1_max_iterations,
        scheduler_config.phase1_max_stagnation,
    );

    let final_schedule = phase2_simulated_annealing(
        after_phase1,
        classes,
        rooms,
        courses,
        programs,
        time_config,
        scheduler_config.phase2_iterations,
        scheduler_config.phase2_initial_temperature,
        scheduler_config.phase2_cooling_rate,
    );

    final_schedule
}
