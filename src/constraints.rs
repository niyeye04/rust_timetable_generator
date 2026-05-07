// constraints.rs — Hard and soft constraint checkers
use crate::types::{
    Class, ClassType, Course, Program, Room, Schedule, ScheduledEntry, TeachingType, TimeConfig,
};

// ────────────────────────────────────────────
// HARD CONSTRAINTS
// ─────────────────────────────────────────────

/// HARD: No teacher can be in two places at the same time.
pub fn teacher_conflicts(schedule: &Schedule, classes: &[Class]) -> u32 {
    let mut conflicts = 0;
    for i in 0..schedule.entries.len() {
        for j in (i + 1)..schedule.entries.len() {
            let a = &schedule.entries[i];
            let b = &schedule.entries[j];

            // Check if they share any teacher
            let a_teachers = &classes[a.class_id].teacher_ids;
            let b_teachers = &classes[b.class_id].teacher_ids;
            if !a_teachers.iter().any(|t| b_teachers.contains(t)) {
                continue;
            }

            if slots_overlap(a, b, classes) {
                conflicts += 1;
            }
        }
    }
    conflicts
}

/// HARD: No room can hold two classes at the same time.
pub fn room_conflicts(schedule: &Schedule, classes: &[Class]) -> u32 {
    let mut conflicts = 0;
    for i in 0..schedule.entries.len() {
        for j in (i + 1)..schedule.entries.len() {
            let a = &schedule.entries[i];
            let b = &schedule.entries[j];

            if a.room_id != b.room_id {
                continue;
            }
            if slots_overlap(a, b, classes) {
                conflicts += 1;
            }
        }
    }
    conflicts
}

/// HARD: No student program can attend two classes at the same time.
pub fn program_conflicts(schedule: &Schedule, classes: &[Class]) -> u32 {
    let mut conflicts = 0;
    for i in 0..schedule.entries.len() {
        for j in (i + 1)..schedule.entries.len() {
            let a = &schedule.entries[i];
            let b = &schedule.entries[j];

            let a_programs = &classes[a.class_id].program_ids;
            let b_programs = &classes[b.class_id].program_ids;
            let shared_program = a_programs.iter().any(|p| b_programs.contains(p));

            if !shared_program {
                continue;
            }

            if slots_overlap(a, b, classes) {
                conflicts += 1;
            }
        }
    }
    conflicts
}

/// HARD: A class must be placed in one of its allowed rooms.
pub fn wrong_room_assignments(schedule: &Schedule, classes: &[Class]) -> u32 {
    schedule
        .entries
        .iter()
        .filter(|e| !classes[e.class_id].allowed_room_ids.contains(&e.room_id))
        .count() as u32
}

/// HARD: A class must not cross a day boundary.
pub fn day_boundary_violations(schedule: &Schedule, classes: &[Class], config: &TimeConfig) -> u32 {
    schedule
        .entries
        .iter()
        .filter(|e| {
            let duration = classes[e.class_id].duration_slots;
            let start_day = e.start_slot / config.slots_per_day;
            let end_day = (e.start_slot + duration - 1) / config.slots_per_day;
            start_day != end_day
        })
        .count() as u32
}

/// HARD: Each class must have a teaching type that its course allows.
// pub fn invalid_teaching_types(schedule: &Schedule, classes: &[Class], courses: &[Course]) -> u32 {
//     let mut violations = 0;
//     for entry in &schedule.entries {
//         let class = &classes[entry.class_id];
//         let course = &courses[class.course_id];

//         let teaching_type = match class.class_type {
//             ClassType::Lecture => TeachingType::Lecture,
//             ClassType::Tutorial => TeachingType::Tutorial,
//             ClassType::Lab => TeachingType::Lab,
//         };

//         if !course.allowed_teachings.contains(&teaching_type) {
//             violations += 1;
//         }
//     }
//     violations
// }

/// HARD: Each course must have the REQUIRED number of sessions for each teaching type.
pub fn missing_teaching_types(classes: &[Class], courses: &[Course]) -> u32 {
    let mut violations = 0;

    for course in courses {
        let mut scheduled: std::collections::HashMap<ClassType, u16> = std::collections::HashMap::new();

        // Count scheduled sessions per type for this course
        for class in classes.iter().filter(|c| c.course_id == course.id) {
            *scheduled.entry(class.class_type).or_insert(0) += 1;
        }

        // Check against requirements
        for required in &course.allowed_teachings {
            let required_num = required.required_sessions();
            let actual_num = *scheduled.get(&required.to_class_type()).unwrap_or(&0);

            if actual_num < required_num {
                violations += (required_num - actual_num) as u32;
            }
        }
    }
    violations
}


/// HARD: Validate class durations match teaching type standards.
pub fn invalid_class_durations(classes: &[Class]) -> u32 {
    let mut violations = 0;
    for class in classes {
        match class.class_type {
            ClassType::Lecture => {
                if class.duration_slots != 4 {
                    violations += 1;
                }
            }
            ClassType::Tutorial | ClassType::Lab => {
                if class.duration_slots != 2 {
                    violations += 1;
                }
            }
        }
    }
    violations
}

/// Sum of ALL hard constraint violations.
pub fn hard_cost(
    schedule: &Schedule,
    classes: &[Class],
    courses: &[Course],
    config: &TimeConfig,
) -> u32 {
    teacher_conflicts(schedule, classes)
        + room_conflicts(schedule, classes)
        + program_conflicts(schedule, classes)
        + wrong_room_assignments(schedule, classes)
        + day_boundary_violations(schedule, classes, config)
       // + invalid_teaching_types(schedule, classes, courses)
        + missing_teaching_types(classes, courses)
        + invalid_class_durations(classes)
}

// ─────────────────────────────────────────────
// SOFT CONSTRAINTS
// ─────────────────────────────────────────────

/// SOFT: Penalize programs having two lectures with no break between them.
pub fn consecutive_lectures_penalty(
    schedule: &Schedule,
    classes: &[Class],
    config: &TimeConfig,
) -> u32 {
    let mut penalty = 0u32;

    // Get all unique program IDs
    let program_ids: Vec<usize> = {
        let mut ids: Vec<usize> = classes
            .iter()
            .flat_map(|c| c.program_ids.iter().cloned())
            .collect();
        ids.sort();
        ids.dedup();
        ids
    };

    for &program_id in &program_ids {
        // Group classes by day for this program
        for day in 0..config.days as u16 {
            // Collect all lecture slots for this program on this day
            let mut lecture_slots: Vec<u16> = schedule
                .entries
                .iter()
                .filter(|e| {
                    let class = &classes[e.class_id];
                    class.program_ids.contains(&program_id)
                        && class.class_type == ClassType::Lecture
                })
                .flat_map(|e| {
                    let duration = classes[e.class_id].duration_slots;
                    let end_slot = e.start_slot + duration;
                    (e.start_slot..end_slot)
                        .filter(|&s| s / config.slots_per_day == day)
                        .collect::<Vec<u16>>()
                })
                .collect();

            if lecture_slots.len() < 2 {
                continue; // No need to check if less than 2 lectures
            }

            lecture_slots.sort();
            lecture_slots.dedup();

            // Check every pair of consecutive lectures on this day
            for i in 0..lecture_slots.len() - 1 {
                let current_end = lecture_slots[i]; // end of this lecture block
                let next_start = lecture_slots[i + 1]; // start of next lecture block

                // If next lecture starts immediately after current one ends → penalty
                if next_start == current_end {
                    penalty += 5; // 1 penalty per bad pair
                }
            }
        }
    }

    penalty
}

/// SOFT: Minimize big gaps in a student's day (gentler version)
pub fn program_idle_gaps(schedule: &Schedule, classes: &[Class], config: &TimeConfig) -> u32 {
    let all_program_ids: Vec<usize> = {
        let mut ids: Vec<usize> = classes
            .iter()
            .flat_map(|c| c.program_ids.iter().cloned())
            .collect();
        ids.sort();
        ids.dedup();
        ids
    };

    let mut total_penalty = 0u32;

    for &program_id in &all_program_ids {
        for day in 0..config.days as u16 {
            let mut busy_slots: Vec<u16> = schedule
                .entries
                .iter()
                .filter(|e| classes[e.class_id].program_ids.contains(&program_id))
                .flat_map(|e| {
                    let duration = classes[e.class_id].duration_slots;
                    (e.start_slot..e.start_slot + duration)
                        .filter(|&s| s / config.slots_per_day == day)
                        .collect::<Vec<u16>>()
                })
                .collect();

            busy_slots.sort();
            busy_slots.dedup();

            if busy_slots.len() < 2 {
                continue;
            }

            let first = *busy_slots.first().unwrap();
            let last = *busy_slots.last().unwrap();
            let total_span = last - first + 1;
            let occupied = busy_slots.len() as u16;
            let gaps = total_span - occupied;

            // Much gentler penalty: only penalize large gaps
            if gaps > 6 {
                // more than 3 hours of gaps
                total_penalty += (gaps as u32) * 3; // reduced multiplier
            } else if gaps > 3 {
                total_penalty += gaps as u32;
            }
        }
    }
    total_penalty
}

/// SOFT: Minimize wasted space in rooms (underutilization penalty).
pub fn room_utilization_penalty(
    schedule: &Schedule,
    classes: &[Class],
    rooms: &[Room],
    programs: &[Program],
) -> u32 {
    let mut penalty = 0;
    for entry in &schedule.entries {
        let class = &classes[entry.class_id];
        let room = &rooms[entry.room_id];

        let total_students: u32 = class
            .program_ids
            .iter()
            .map(|&pid| programs.get(pid).map_or(0, |p| p.size))
            .sum();

        if total_students > room.capacity {
            penalty += 1000; // Should be prevented by hard constraints
            continue;
        }

        let utilization = total_students as f64 / room.capacity as f64;
        if utilization < 0.8 {
            let underutilization = (0.8 - utilization) / 0.8;
            // Reduce from 1000.0 down to 20.0 or 30.0
            let penalty_amount = (underutilization * 20.0) as u32;
            penalty += penalty_amount;
        }
    }
    penalty
}

/// SOFT: Lectures should come before Tutorials/Labs for the same course.
pub fn class_type_ordering(schedule: &Schedule, classes: &[Class]) -> u32 {
    let mut violations = 0;
    let course_ids: Vec<usize> = {
        let mut s: Vec<usize> = classes.iter().map(|c| c.course_id).collect();
        s.sort();
        s.dedup();
        s
    };

    for course_id in course_ids {
        let course_entries: Vec<&ScheduledEntry> = schedule
            .entries
            .iter()
            .filter(|e| classes[e.class_id].course_id == course_id)
            .collect();

        for a in &course_entries {
            for b in &course_entries {
                let a_type = &classes[a.class_id].class_type;
                let b_type = &classes[b.class_id].class_type;

                let a_is_practical = *a_type == ClassType::Tutorial || *a_type == ClassType::Lab;
                let b_is_lecture = *b_type == ClassType::Lecture;

                // If practical happens BEFORE lecture → violation
                if a_is_practical && b_is_lecture && a.start_slot < b.start_slot {
                    violations += 10;
                }
            }
        }
    }
    violations
}

/// SOFT: Encourage even distribution of classes across the days.
// pub fn day_balance_penalty(
//     schedule: &Schedule,
//     classes: &[Class],
//     config: &TimeConfig,
// ) -> u32 {
//     if config.days == 0 {
//         return 0;
//     }

//     // Count how many classes start on each day
//     let mut day_counts = vec![0u32; config.days as usize];

//     for entry in &schedule.entries {
//         let day = (entry.start_slot / config.slots_per_day) as usize;
//         if day < day_counts.len() {
//             day_counts[day] += 1;
//         }
//     }

//     // Calculate average classes per day
//     let total_classes = schedule.entries.len() as u32;
//     let average = total_classes as f64 / config.days as f64;

//     let mut penalty = 0u32;

//     for &count in &day_counts {
//         let diff = (count as f64 - average).abs();   // how far from average
//         // Penalize bigger deviations more (quadratic penalty)
//         penalty += (diff * diff * 2.0) as u32;       // ×2 makes it stronger
//     }

//     penalty
// }

/// SOFT: Encourage reasonable balance across days (not too strict)
pub fn day_balance_penalty(schedule: &Schedule, classes: &[Class], config: &TimeConfig) -> u32 {
    let mut day_counts = vec![0u32; config.days as usize];

    for entry in &schedule.entries {
        let day = (entry.start_slot / config.slots_per_day) as usize;
        if day < day_counts.len() {
            day_counts[day] += 1;
        }
    }

    let total = schedule.entries.len() as f64;
    let average = total / config.days as f64;

    let mut penalty = 0u32;

    for &count in &day_counts {
        let diff = (count as f64 - average).abs();
        // Much softer penalty
        penalty += (diff * 8.0) as u32; // was *2.0 before — too harsh
    }

    penalty
}

/// Total soft cost
pub fn soft_cost(
    schedule: &Schedule,
    classes: &[Class],
    rooms: &[Room],
    programs: &[Program],
    config: &TimeConfig,
) -> u32 {
    program_idle_gaps(schedule, classes, config)
        + class_type_ordering(schedule, classes)
        + room_utilization_penalty(schedule, classes, rooms, programs)
        + consecutive_lectures_penalty(schedule, classes, config)
        + day_balance_penalty(schedule, classes, config)
}

/// Combined total cost used by the algorithm.
// pub fn total_cost(
//     schedule: &Schedule,
//     classes: &[Class],
//     rooms: &[Room],
//     programs: &[Program],
//     config: &TimeConfig,
//     courses: &[Course],
// ) -> u32 {
//     let hard = hard_cost(schedule, classes,courses,config, );
//     let soft = soft_cost(schedule, classes, rooms, programs, config);
//     hard * 1000 + soft
// }

// ─────────────────────────────────────────────
// HELPER FUNCTIONS
// ─────────────────────────────────────────────

fn slots_overlap(a: &ScheduledEntry, b: &ScheduledEntry, classes: &[Class]) -> bool {
    let a_start = a.start_slot;
    let a_end = a_start + classes[a.class_id].duration_slots;
    let b_start = b.start_slot;
    let b_end = b_start + classes[b.class_id].duration_slots;

    a_start < b_end && b_start < a_end
}
