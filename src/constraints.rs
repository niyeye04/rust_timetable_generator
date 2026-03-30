// constraints.rs — Hard and soft constraint checkers
//
// Each function takes a schedule + supporting data and returns a penalty score.
// Hard constraints:  must be 0 for a valid schedule.
// Soft constraints:  we minimize these, but violations are tolerated.
//
// The total cost function = hard_cost * BIG_WEIGHT + soft_cost
// The algorithm drives this toward zero.

use crate::types::{Class, ClassType, Program, Room, SLOTS_PER_DAY, Schedule, ScheduledEntry, Course, TeachingType};

// ─────────────────────────────────────────────
//  HARD CONSTRAINTS
// ─────────────────────────────────────────────

/// HARD: No teacher can be in two places at the same time.
/// Returns number of teacher conflicts found.
pub fn teacher_conflicts(schedule: &Schedule, classes: &[Class]) -> u32 {
    let mut conflicts = 0;

    for i in 0..schedule.entries.len() {
        for j in (i + 1)..schedule.entries.len() {
            let a = &schedule.entries[i];
            let b = &schedule.entries[j];

            // Only care if same teacher
            if classes[a.class_id].teacher_id != classes[b.class_id].teacher_id {
                continue;
            }

            // Check if they overlap in time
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

            // Check if any program appears in both classes
            let a_programs = &classes[a.class_id].program_ids;
            let b_programs = &classes[b.class_id].program_ids;
            let shared_program = a_programs.iter().any(|g| b_programs.contains(g));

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
/// e.g. a 2-slot class can't start at slot 25 (last slot of Monday) and bleed into Tuesday.
pub fn day_boundary_violations(schedule: &Schedule, classes: &[Class]) -> u32 {
    schedule
        .entries
        .iter()
        .filter(|e| {
            let duration = classes[e.class_id].duration_slots;
            let start_day = e.start_slot / SLOTS_PER_DAY;
            let end_day = (e.start_slot + duration - 1) / SLOTS_PER_DAY;
            start_day != end_day
        })
        .count() as u32
}

/// HARD: Each class must have a teaching type that its course allows
pub fn invalid_teaching_types(schedule: &Schedule, classes: &[Class], courses: &[Course]) -> u32 {
    let mut violations = 0;
    
    for entry in &schedule.entries {
        let class = &classes[entry.class_id];
        let course = &courses[class.course_id];
        
        // Convert ClassType to TeachingType for comparison
        let teaching_type = match class.class_type {
            ClassType::Lecture => TeachingType::Lecture,
            ClassType::Tutorial => TeachingType::Tutorial,  // Exercise maps to Tutorial
            ClassType::Lab => TeachingType::Lab,
        };
        
        // Check if this teaching type is allowed for this course
        if !course.allowed_teachings.contains(&teaching_type) {
            violations += 1;
        }
    }
    
    violations
}

/// HARD: Each course must have all its required teaching types scheduled
pub fn missing_teaching_types(schedule: &Schedule, classes: &[Class], courses: &[Course]) -> u32 {
    let mut violations = 0;
    
    for course in courses {
        // Track which teaching types we've actually scheduled
        // let mut scheduled_types = Vec::new();
        
        // Find all classes for this course
        let course_classes: Vec<&Class> = classes
            .iter()
            .filter(|c| c.course_id == course.id)
            .collect();
        
        // Check if each required teaching type has at least one class
        for required_type in &course.allowed_teachings {
            let has_class = course_classes.iter().any(|class| {
                match (required_type, &class.class_type) {
                    (TeachingType::Lecture, ClassType::Lecture) => true,
                    (TeachingType::Tutorial, ClassType::Tutorial) => true,
                    (TeachingType::Lab, ClassType::Lab) => true,
                    _ => false,
                }
            });
            
            if !has_class {
                violations += 1;
                println!("course {} missing required teaching type {:?}", 
                         course.code, required_type);
            }
        }
    }
    
    violations
}

/// HARD: Validate class durations match teaching type standards
pub fn invalid_class_durations(classes: &[Class]) -> u32 {
    let mut violations = 0;
    
    for class in classes {
        match class.class_type {
            ClassType::Lecture => {
                if class.duration_slots != 4 {
                    violations += 1;
                    println!(
                        "⚠️  Class {} (Lecture) has {} slots - should be 4 slots (2 hours)",
                        class.id, class.duration_slots
                    );
                }
            }
            ClassType::Tutorial | ClassType::Lab => {
                if class.duration_slots != 2 {
                    violations += 1;
                    println!(
                        "⚠️  Class {} ({:?}) has {} slots - should be 2 slots (1 hour)",
                        class.id, class.class_type, class.duration_slots
                    );
                }
            }
        }
    }
    
    violations
}

/// Sum of ALL hard constraint violations.
/// This must reach 0 for the schedule to be valid.
pub fn hard_cost(schedule: &Schedule, classes: &[Class]) -> u32 {
    teacher_conflicts(schedule, classes)
        + room_conflicts(schedule, classes)
        + program_conflicts(schedule, classes)
        + wrong_room_assignments(schedule, classes)
        + day_boundary_violations(schedule, classes)
        + invalid_class_durations(classes)  
}

// ─────────────────────────────────────────────
//  SOFT CONSTRAINTS
// ─────────────────────────────────────────────

/// SOFT: For each program, minimize gaps between classes on the same day.
/// A "gap" is an empty slot between two classes for the same program.
/// e.g. Class at 9:00, nothing at 10:00–11:00, class again at 11:00 = 2 gap slots.
pub fn program_idle_gaps(schedule: &Schedule, classes: &[Class]) -> u32 {
    let all_program_ids: Vec<usize> = {
        let mut ids: Vec<usize> = classes
            .iter()
            .flat_map(|c| c.program_ids.iter().cloned())
            .collect();
        ids.sort();
        ids.dedup();
        ids
    };

    let mut total_gaps = 0;

    for program_id in all_program_ids {
        for day in 0..5u16 {
            // Collect all slots this program has class on this day
            let mut busy_slots: Vec<u16> = schedule
                .entries
                .iter()
                .filter(|e| classes[e.class_id].program_ids.contains(&(program_id as usize)))
                .flat_map(|e| {
                    let duration = classes[e.class_id].duration_slots;
                    (e.start_slot..e.start_slot + duration)
                        .filter(|&s| s / SLOTS_PER_DAY == day)
                        .collect::<Vec<u16>>()
                })
                .collect();

            busy_slots.sort();
            busy_slots.dedup();

            if busy_slots.len() < 2 {
                continue;
            }

            // Count gaps between first and last class of the day
            let first = *busy_slots.first().unwrap();
            let last = *busy_slots.last().unwrap();
            let total_span = last - first + 1;
            let occupied = busy_slots.len() as u16;
            total_gaps += (total_span - occupied) as u32;
        }
    }

    total_gaps
}

/// SOFT: Minimize wasted space in rooms
/// Penalizes when a room is much larger than needed for the class size.
/// The penalty is proportional to the wasted capacity ratio.
pub fn room_utilization_penalty(
    schedule: &Schedule, 
    classes: &[Class], 
    rooms: &[Room], 
    programs: &[Program]
) -> u32 {
    let mut penalty = 0;
    
    for entry in &schedule.entries {
        let class = &classes[entry.class_id];
        let room = &rooms[entry.room_id];
        
        // Calculate total program size for this class
        let total_students: u32 = class
            .program_ids
            .iter()
            .map(|&gid| programs[gid].size)
            .sum();
        
        // Skip if room is too small (this should be caught by hard constraints)
        if total_students > room.capacity {
            penalty += 1000; // Severe penalty - shouldn't happen
            continue;
        }
        
        // Calculate utilization percentage
        let utilization = total_students as f64 / room.capacity as f64;
        
        // Penalize underutilization (less than 80% full)
        // The penalty increases exponentially as utilization drops
        if utilization < 0.8 {
            // 80% full = 0 penalty
            // 50% full = 300 penalty
            // 30% full = 700 penalty
            // 10% full = 900 penalty
            let underutilization = (0.8 - utilization) / 0.8; // 0 to 1 scale
            let penalty_amount = (underutilization * 1000.0) as u32;
            penalty += penalty_amount;
        }
    }
    
    penalty
}

/// SOFT: Lectures should come before exercises/labs for the same course_id.
/// Returns count of ordering violations.
// pub fn class_type_ordering(schedule: &Schedule, classes: &[Class]) -> u32 {
//     use crate::types::ClassType;
//     let mut violations = 0;

//     // program entries by course_id
//     let courses: Vec<usize> = {
//         let mut s: Vec<usize> = classes.iter().map(|c| c.course_id.clone()).collect();
//         s.sort();
//         s.dedup();
//         s
//     };

//     for course_id in courses {
//         let course_entries: Vec<&ScheduledEntry> = schedule
//             .entries
//             .iter()
//             .filter(|e| classes[e.class_id].course_id == course_id)
//             .collect();

//         for a in &course_entries {
//             for b in &course_entries {
//                 let a_type = &classes[a.class_id].class_type;
//                 let b_type = &classes[b.class_id].class_type;

//                 // Lecture should come before Exercise or Lab
//                 // If a is Exercise/Lab and b is Lecture but b starts later → violation
//                 let a_is_later = a.start_slot > b.start_slot;
//                 if a_is_later {
//                     if *b_type == ClassType::Lecture
//                         && (*a_type == ClassType::Tutorial || *a_type == ClassType::Lab)
//                     {
//                         violations += 1;
//                     }
//                 }
//             }
//         }
//     }

//     violations
// }

pub fn class_type_ordering(schedule: &Schedule, classes: &[Class]) -> u32 {
    use crate::types::ClassType;
    let mut violations = 0;

    let courses: Vec<usize> = {
        let mut s: Vec<usize> = classes.iter().map(|c| c.course_id).collect();
        s.sort();
        s.dedup();
        s
    };

    for course_id in courses {
        let course_entries: Vec<&ScheduledEntry> = schedule
            .entries
            .iter()
            .filter(|e| classes[e.class_id].course_id == course_id)
            .collect();

        for a in &course_entries {
            for b in &course_entries {
                let a_type = &classes[a.class_id].class_type;
                let b_type = &classes[b.class_id].class_type;
                
                // Check if a is Lab/Exercise and b is Lecture
                let a_is_practical = *a_type == ClassType::Tutorial || *a_type == ClassType::Lab;
                let b_is_lecture = *b_type == ClassType::Lecture;
                
                // If practical happens BEFORE lecture, that's a violation
                if a_is_practical && b_is_lecture && a.start_slot < b.start_slot {
                    violations += 1;
                }
            }
        }
    }
    
    violations
}

/// Total soft cost — minimize this after hard cost is zero.
// pub fn soft_cost(schedule: &Schedule, classes: &[Class]) -> u32 {
//     program_idle_gaps(schedule, classes) + class_type_ordering(schedule, classes) + room_utilization_penalty(schedule, classes, rooms, programs)
// }

pub fn soft_cost(
    schedule: &Schedule, 
    classes: &[Class], 
    rooms: &[Room],
    programs: &[Program]
) -> u32 {
    program_idle_gaps(schedule, classes)
        + class_type_ordering(schedule, classes)
        + room_utilization_penalty(schedule, classes, rooms, programs)  // Add this
        // + optimal_room_matching_penalty(schedule, classes, rooms, programs)  // Or this
}

/// Combined cost used by the algorithm.
/// Hard violations are weighted heavily so they're always fixed first.
pub fn total_cost(schedule: &Schedule, classes: &[Class],rooms: &[Room],programs: &[Program]) -> u32 {
    let hard = hard_cost(schedule, classes);
    let soft = soft_cost(schedule, classes, rooms,programs);
    hard * 1000 + soft
}

// ─────────────────────────────────────────────
//  HELPER: Do two scheduled entries overlap in time?
// ─────────────────────────────────────────────
fn slots_overlap(a: &ScheduledEntry, b: &ScheduledEntry, classes: &[Class]) -> bool {
    let a_start = a.start_slot;
    let a_end = a_start + classes[a.class_id].duration_slots;
    let b_start = b.start_slot;
    let b_end = b_start + classes[b.class_id].duration_slots;

    // They overlap if one starts before the other ends
    a_start < b_end && b_start < a_end
}
