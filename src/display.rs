// // display.rs — Human-readable schedule output to the terminal
// //
// // Later this will feed into PDF generation and JSON API responses.
// // For now it prints clean timetables to stdout.

// use crate::types::{Class, Group, Room, Schedule, Teacher, slot_to_day_time, SLOTS_PER_DAY};

// /// Print the full schedule, grouped by day then time
// pub fn print_full_schedule(
//     schedule: &Schedule,
//     classes: &[Class],
//     teachers: &[Teacher],
//     rooms: &[Room],
//     groups: &[Group],
// ) {
//     println!("\n{}", "═".repeat(70));
//     println!("  GENERATED TIMETABLE");
//     println!("{}\n", "═".repeat(70));

//     let day_names = ["Monday", "Tuesday", "Wednesday", "Thursday", "Friday"];

//     for (day_idx, day_name) in day_names.iter().enumerate() {
//         let day_entries: Vec<_> = schedule
//             .entries
//             .iter()
//             .filter(|e| (e.start_slot / SLOTS_PER_DAY) as usize == day_idx)
//             .collect();

//         if day_entries.is_empty() {
//             continue;
//         }

//         println!("── {} ──", day_name);

//         let mut sorted = day_entries.clone();
//         sorted.sort_by_key(|e| e.start_slot);

//         for entry in sorted {
//             let class = &classes[entry.class_id];
//             let teacher = &teachers[class.teacher_id];
//             let room = &rooms[entry.room_id];

//             let (_, start_time) = slot_to_day_time(entry.start_slot);
//             let end_slot = entry.start_slot + class.duration_slots;
//             let end_time_in_day = end_slot % SLOTS_PER_DAY;
//             let (_, end_time) = slot_to_day_time((entry.start_slot / SLOTS_PER_DAY) * SLOTS_PER_DAY + end_time_in_day);

//             let group_names: Vec<&str> = class
//                 .group_ids
//                 .iter()
//                 .map(|&gid| groups[gid].name.as_str())
//                 .collect();

//             println!(
//                 "  {:5} – {:5}  |  {:20}  |  {:10}  |  {}  |  {}",
//                 start_time,
//                 end_time,
//                 class.subject_id,
//                 format!("{:?}", class.class_type),
//                 teacher.name,
//                 room.name,
//             );
//             println!("               |  Groups: {}", group_names.join(", "));
//             println!();
//         }
//     }
// }

// /// Print a timetable filtered for one teacher
// pub fn print_teacher_schedule(
//     teacher_id: usize,
//     schedule: &Schedule,
//     classes: &[Class],
//     teachers: &[Teacher],
//     rooms: &[Room],
//     groups: &[Group],
// ) {
//     println!("\n{}", "─".repeat(60));
//     println!("  Schedule for: {}", teachers[teacher_id].name);
//     println!("{}\n", "─".repeat(60));

//     let entries = schedule.for_teacher(teacher_id, classes);
//     print_entries(&entries, classes, teachers, rooms, groups);
// }

// /// Print a timetable filtered for one student group
// pub fn print_group_schedule(
//     group_id: usize,
//     schedule: &Schedule,
//     classes: &[Class],
//     teachers: &[Teacher],
//     rooms: &[Room],
//     groups: &[Group],
// ) {
//     println!("\n{}", "─".repeat(60));
//     println!("  Schedule for: {}", groups[group_id].name);
//     println!("{}\n", "─".repeat(60));

//     let entries = schedule.for_group(group_id, classes);
//     print_entries(&entries, classes, teachers, rooms, groups);
// }

// fn print_entries(
//     entries: &[&crate::types::ScheduledEntry],
//     classes: &[Class],
//     teachers: &[Teacher],
//     rooms: &[Room],
//     groups: &[Group],
// ) {
//     let day_names = ["Monday", "Tuesday", "Wednesday", "Thursday", "Friday"];
//     let mut sorted = entries.to_vec();
//     sorted.sort_by_key(|e| e.start_slot);

//     let mut current_day = u16::MAX;

//     for entry in sorted {
//         let day_idx = entry.start_slot / SLOTS_PER_DAY;
//         if day_idx != current_day {
//             current_day = day_idx;
//             println!("  {}", day_names[day_idx as usize]);
//         }

//         let class = &classes[entry.class_id];
//         let (_, start_time) = slot_to_day_time(entry.start_slot);
//         let end_slot_in_day = (entry.start_slot % SLOTS_PER_DAY) + class.duration_slots;
//         let end_time = crate::types::slot_to_time(end_slot_in_day);

//         println!(
//             "    {:5}–{:5}  {}  ({:?})  in {}",
//             start_time,
//             end_time,
//             class.subject_id,
//             class.class_type,
//             rooms[entry.room_id].name,
//         );
//     }
// }


// display.rs — Human-readable schedule output to the terminal
//
// Later this will feed into PDF generation and JSON API responses.
// For now it prints clean timetables to stdout.

use crate::types::{Class, Group, Room, Schedule, Subject, Teacher, slot_to_day_time, SLOTS_PER_DAY};

/// Print the full schedule, grouped by day then time
// pub fn print_full_schedule(
//     schedule: &Schedule,
//     classes: &[Class],
//     subjects: &[Subject],
//     teachers: &[Teacher],
//     rooms: &[Room],
//     groups: &[Group],
// ) {
//     println!("\n{}", "═".repeat(70));
//     println!("  GENERATED TIMETABLE");
//     println!("{}\n", "═".repeat(70));

//     let day_names = ["Monday", "Tuesday", "Wednesday", "Thursday", "Friday"];

//     for (day_idx, day_name) in day_names.iter().enumerate() {
//         let day_entries: Vec<_> = schedule
//             .entries
//             .iter()
//             .filter(|e| (e.start_slot / SLOTS_PER_DAY) as usize == day_idx)
//             .collect();

//         if day_entries.is_empty() {
//             continue;
//         }

//         println!("── {} ──", day_name);

//         let mut sorted = day_entries.clone();
//         sorted.sort_by_key(|e| e.start_slot);

//         for entry in sorted {
//             let class = &classes[entry.class_id];
//             let subject = &subjects[class.subject_id];
//             let teacher = &teachers[class.teacher_id];
//             let room = &rooms[entry.room_id];

//             let (_, start_time) = slot_to_day_time(entry.start_slot);
//             let end_slot = entry.start_slot + class.duration_slots;
//             let end_time_in_day = end_slot % SLOTS_PER_DAY;
//             let (_, end_time) = slot_to_day_time((entry.start_slot / SLOTS_PER_DAY) * SLOTS_PER_DAY + end_time_in_day);

//             let group_names: Vec<&str> = class
//                 .group_ids
//                 .iter()
//                 .map(|&gid| groups[gid].name.as_str())
//                 .collect();

//             println!(
//                 "  {:5} – {:5}  |  {:20}  |  {:10}  |  {:15}  |  {}",
//                 start_time,
//                 end_time,
//                 format!("{} ({})", subject.code, subject.name),
//                 format!("{:?}", class.class_type),
//                 teacher.name,
//                 room.name,
//             );
//             println!("               |  Groups: {}", group_names.join(", "));
//             println!();
//         }
//     }
// }

// In display.rs, fix the end time calculation in print_full_schedule
pub fn print_full_schedule(
    schedule: &Schedule,
    classes: &[Class],
    subjects: &[Subject],
    teachers: &[Teacher],
    rooms: &[Room],
    groups: &[Group],
) {
    println!("\n{}", "═".repeat(70));
    println!("  GENERATED TIMETABLE");
    println!("{}\n", "═".repeat(70));

    let day_names = ["Monday", "Tuesday", "Wednesday", "Thursday", "Friday"];

    for (day_idx, day_name) in day_names.iter().enumerate() {
        let day_entries: Vec<_> = schedule
            .entries
            .iter()
            .filter(|e| (e.start_slot / SLOTS_PER_DAY) as usize == day_idx)
            .collect();

        if day_entries.is_empty() {
            continue;
        }

        println!("── {} ──", day_name);

        let mut sorted = day_entries.clone();
        sorted.sort_by_key(|e| e.start_slot);

        for entry in sorted {
            let class = &classes[entry.class_id];
            let subject = &subjects[class.subject_id];
            let teacher = &teachers[class.teacher_id];
            let room = &rooms[entry.room_id];

            let (_, start_time) = slot_to_day_time(entry.start_slot);
            
            // FIX: Calculate end time correctly
            let end_slot_absolute = entry.start_slot + class.duration_slots;
            let (_, end_time) = slot_to_day_time(end_slot_absolute);

            let group_names: Vec<&str> = class
                .group_ids
                .iter()
                .map(|&gid| groups[gid].name.as_str())
                .collect();

            // Format duration for display
            let duration_hours = class.duration_slots as f32 / 2.0;
            let duration_str = if duration_hours == 1.0 {
                "1h".to_string()
            } else if duration_hours == 1.5 {
                "1.5h".to_string()
            } else {
                format!("{}h", duration_hours)
            };

            println!(
                "  {:5} – {:5} ({:>4}) | {:20} | {:10} | {:15} | {}",
                start_time,
                end_time,
                duration_str,
                format!("{} ({})", subject.code, subject.name),
                format!("{:?}", class.class_type),
                teacher.name,
                room.name,
            );
            println!("               |  Groups: {}", group_names.join(", "));
            println!();
        }
    }
}

/// Print a timetable filtered for one teacher
pub fn print_teacher_schedule(
    teacher_id: usize,
    schedule: &Schedule,
    classes: &[Class],
    subjects: &[Subject],
    teachers: &[Teacher],
    rooms: &[Room],
    groups: &[Group],
) {
    println!("\n{}", "─".repeat(60));
    println!("  Schedule for: {}", teachers[teacher_id].name);
    println!("{}\n", "─".repeat(60));

    let entries = schedule.for_teacher(teacher_id, classes);
    print_entries(&entries, classes, subjects, teachers, rooms, groups);
}

/// Print a timetable filtered for one student group
pub fn print_group_schedule(
    group_id: usize,
    schedule: &Schedule,
    classes: &[Class],
    subjects: &[Subject],
    teachers: &[Teacher],
    rooms: &[Room],
    groups: &[Group],
) {
    println!("\n{}", "─".repeat(60));
    println!("  Schedule for: {}", groups[group_id].name);
    println!("{}\n", "─".repeat(60));

    let entries = schedule.for_group(group_id, classes);
    print_entries(&entries, classes, subjects, teachers, rooms, groups);
}

fn print_entries(
    entries: &[&crate::types::ScheduledEntry],
    classes: &[Class],
    subjects: &[Subject],
    teachers: &[Teacher],
    rooms: &[Room],
    groups: &[Group],
) {
    let day_names = ["Monday", "Tuesday", "Wednesday", "Thursday", "Friday"];
    let mut sorted = entries.to_vec();
    sorted.sort_by_key(|e| e.start_slot);

    let mut current_day = u16::MAX;

    for entry in sorted {
        let day_idx = entry.start_slot / SLOTS_PER_DAY;
        if day_idx != current_day {
            current_day = day_idx;
            println!("  {}", day_names[day_idx as usize]);
        }

        let class = &classes[entry.class_id];
        let subject = &subjects[class.subject_id];
        let (_, start_time) = slot_to_day_time(entry.start_slot);
        let end_slot_in_day = (entry.start_slot % SLOTS_PER_DAY) + class.duration_slots;
        let end_time = crate::types::slot_to_time(end_slot_in_day);

        println!(
            "    {:5}–{:5}  {} ({})  {:?}  {}  in {}",
            start_time,
            end_time,
            subject.code,
            subject.name,
            class.class_type,
            teachers[class.teacher_id].name,
            rooms[entry.room_id].name,
        );
    }
}

pub fn print_schedule_summary(schedule: &Schedule, classes: &[Class], subjects: &[Subject]) {
    println!("\n📊 Schedule Summary:");
    println!("   Total classes scheduled: {}", schedule.entries.len());
    
    for entry in &schedule.entries {
        let class = &classes[entry.class_id];
        let subject = &subjects[class.subject_id];
        let (day, start_time) = slot_to_day_time(entry.start_slot);
        let end_slot = entry.start_slot + class.duration_slots;
        let (_, end_time) = slot_to_day_time(end_slot);
        
        println!(
            "   • {}: {} {} ({:?}) - {} to {} ({} slots)",
            day,
            subject.code,
            subject.name,
            class.class_type,
            start_time,
            end_time,
            class.duration_slots
        );
    }
}
