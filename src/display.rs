// display.rs — Functions to nicely print the generated timetable
// For debugging purposes 
use crate::types::{Class, Course, Program, Room, Schedule, ScheduledEntry, Teacher, TimeConfig};

/// Print the full weekly timetable
pub fn print_full_schedule(
    schedule: &Schedule,
    classes: &[Class],
    courses: &[Course],
    teachers: &[Teacher],
    rooms: &[Room],
    programs: &[Program],
    config: &TimeConfig,
) {
    println!("\n{}", "═".repeat(85));
    println!("                  GENERATED TIMETABLE");
    println!("{}", "═".repeat(85));

    let day_names = ["Monday", "Tuesday", "Wednesday", "Thursday", "Friday"];

    for (day_idx, day_name) in day_names.iter().enumerate() {
        let day_entries: Vec<&ScheduledEntry> = schedule
            .entries
            .iter()
            .filter(|e| (e.start_slot / config.slots_per_day) as usize == day_idx)
            .collect();

        if day_entries.is_empty() {
            continue;
        }

        println!("\n── {} ──", day_name);

        let mut sorted = day_entries.clone();
        sorted.sort_by_key(|e| e.start_slot);

        for entry in sorted {
            let class = &classes[entry.class_id];
            let course = &courses[class.course_id];
            let room = &rooms[entry.room_id];

            let (_, start_time) = config.slot_to_day_time(entry.start_slot);
            let end_slot = entry.start_slot + class.duration_slots;
            let (_, end_time) = config.slot_to_day_time(end_slot);

            let program_names: Vec<&str> = class
                .program_ids
                .iter()
                .filter_map(|&pid| programs.get(pid).map(|p| p.name.as_str()))
                .collect();

            let duration_hours =
                class.duration_slots as f32 * (config.minutes_per_slot as f32 / 60.0);
            let duration_str = format!("{:.1}h", duration_hours).replace(".0h", "h");

            println!(
                "  {:5} – {:5}  ({:>5}) | {:25} | {:12} | {:20} | {}",
                start_time,
                end_time,
                duration_str,
                format!("{} - {}", course.code, course.name),
                format!("{:?}", class.class_type),
                room.name,
                get_teacher_name(class, teachers)
            );

            if !program_names.is_empty() {
                println!("    └─ Programs: {}", program_names.join(", "));
            }
            println!();
        }
    }
    println!("{}", "═".repeat(85));
}

/// Safe way to get teacher name (since Class has Vec<teacher_ids>)
fn get_teacher_name(class: &Class, teachers: &[Teacher]) -> String {
    if let Some(&tid) = class.teacher_ids.first() {
        if let Some(t) = teachers.get(tid) {
            return t.name.clone();
        }
    }
    "No Teacher".to_string()
}

/// Print schedule for one teacher
pub fn print_teacher_schedule(
    teacher_id: usize,
    schedule: &Schedule,
    classes: &[Class],
    courses: &[Course],
    teachers: &[Teacher],
    rooms: &[Room],
    programs: &[Program],
    config: &TimeConfig,
) {
    println!("\n{}", "─".repeat(70));
    println!(
        " TEACHER TIMETABLE: {}",
        teachers.get(teacher_id).map_or("Unknown", |t| &t.name)
    );
    println!("{}", "─".repeat(70));

    let entries = schedule.for_teacher(teacher_id, classes);
    print_entries(
        &entries, classes, courses, teachers, rooms, programs, config,
    );
}

/// Print schedule for one program
pub fn print_program_schedule(
    program_id: usize,
    schedule: &Schedule,
    classes: &[Class],
    courses: &[Course],
    teachers: &[Teacher],
    rooms: &[Room],
    programs: &[Program],
    config: &TimeConfig,
) {
    println!("\n{}", "─".repeat(70));
    println!(
        " PROGRAM TIMETABLE: {}",
        programs.get(program_id).map_or("Unknown", |p| &p.name)
    );
    println!("{}", "─".repeat(70));

    let entries = schedule.for_program(program_id, classes);
    print_entries(
        &entries, classes, courses, teachers, rooms, programs, config,
    );
}

/// Common helper to print entries (used by teacher and program views)
fn print_entries(
    entries: &[&ScheduledEntry],
    classes: &[Class],
    courses: &[Course],
    teachers: &[Teacher],
    rooms: &[Room],
    programs: &[Program],
    config: &TimeConfig,
) {
    if entries.is_empty() {
        println!("  No classes scheduled.");
        return;
    }

    let mut sorted: Vec<&ScheduledEntry> = entries.to_vec();
    sorted.sort_by_key(|e| e.start_slot);

    let day_names = ["Monday", "Tuesday", "Wednesday", "Thursday", "Friday"];
    let mut current_day = u16::MAX;

    for entry in sorted {
        let day_idx = (entry.start_slot / config.slots_per_day) as usize;

        if day_idx != current_day as usize {
            current_day = day_idx as u16;
            if day_idx < day_names.len() {
                println!("\n {}", day_names[day_idx]);
            }
        }

        let class = &classes[entry.class_id];
        let course = &courses[class.course_id];
        let room = &rooms[entry.room_id];

        let (_, start_time) = config.slot_to_day_time(entry.start_slot);
        let end_slot = entry.start_slot + class.duration_slots;
        let (_, end_time) = config.slot_to_day_time(end_slot);

        println!(
            "   {:5} – {:5}   {:>6}   {}   ({:?})   {}   @ {}",
            start_time,
            end_time,
            format!("({} slots)", class.duration_slots),
            format!("{} - {}", course.code, course.name),
            class.class_type,
            get_teacher_name(class, teachers),
            room.name
        );
    }
}

/// Compact summary
pub fn print_schedule_summary(
    schedule: &Schedule,
    classes: &[Class],
    courses: &[Course],
    config: &TimeConfig,
) {
    println!("\n SCHEDULE SUMMARY");
    println!("Total classes: {}", schedule.entries.len());
    //println!("─".repeat(60));

    for entry in &schedule.entries {
        let class = &classes[entry.class_id];
        let course = &courses[class.course_id];

        let (day, start_time) = config.slot_to_day_time(entry.start_slot);
        let end_slot = entry.start_slot + class.duration_slots;
        let (_, end_time) = config.slot_to_day_time(end_slot);

        println!(
            " • {} | {} – {} | {} ({:?}) | {} slots",
            day, start_time, end_time, course.code, class.class_type, class.duration_slots
        );
    }
}
