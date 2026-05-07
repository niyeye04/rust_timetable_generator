// main.rs — University Timetable Generator
mod constraints;
mod display;
mod scheduler;
mod types;
mod pdf;

use types::{
    Class, ClassType, Course, Program, Room, RoomType, Teacher, TeachingType, TimeConfig,
};
use scheduler::{generate, SchedulerConfig};
use display::print_schedule_summary;
use pdf::{generate_timetable_pdf, PdfConfig};

fn main() {
    println!("UNIVERSITY TIMETABLE GENERATOR");
    println!("{}", "═".repeat(80));

    // ─────────────────────────────────────────
    // TIME CONFIG
    // ─────────────────────────────────────────
    let time_config = TimeConfig {
        start_hour: 7,
        start_minute: 30,
        minutes_per_slot: 30,
        slots_per_day: 26,
        days: 5,
    };

    // if let Err(e) = time_config.validate() {
    //     eprintln!("TimeConfig Error: {}", e);
    //     return;
    // }

    println!(" Time Config: 7:30 AM – 8:30 PM ({} slots/day)", time_config.slots_per_day);

    // ─────────────────────────────────────────
    // GENERATE TEST DATA
    // ─────────────────────────────────────────
    let (teachers, rooms, programs, courses) = generate_stress_test_data();

    // ─────────────────────────────────────────
    // GENERATE CLASSES based on required_sessions
    // ─────────────────────────────────────────
    let classes = generate_classes(&courses, &rooms);

    println!("\nDATASET STATISTICS:");
    println!(" • Teachers: {}", teachers.len());
    println!(" • Rooms: {}", rooms.len());
    println!(" • Programs: {}", programs.len());
    println!(" • Courses: {}", courses.len());
    println!(" • Classes to schedule: {}", classes.len());

    // ─────────────────────────────────────────
    // SCHEDULER CONFIG
    // ─────────────────────────────────────────
    let scheduler_config = SchedulerConfig {
        phase1_max_iterations: 80_000,
        phase1_max_stagnation: 800,
        phase2_iterations: 15_000,
        phase2_initial_temperature: 3.0,
        phase2_cooling_rate: 0.995,
    };

    println!("\n Starting timetable generation...");
    let schedule = generate(&classes, &rooms, &courses,   &programs, &time_config, scheduler_config);

    // ─────────────────────────────────────────
    // RESULTS
    // ─────────────────────────────────────────
    let hard = constraints::hard_cost(&schedule, &classes, &courses, &time_config);
    let soft = constraints::soft_cost(&schedule, &classes, &rooms, &programs, &time_config);

    println!("\n╔══════════════════════════════════════════════════╗");
    println!("║                    FINAL RESULTS                 ║");
    println!("╠══════════════════════════════════════════════════╣");
    println!("║ Hard Constraints : {:>5}                          ║", hard);
    println!("║ Soft Constraints : {:>5}                          ║", soft);
    println!("║ Scheduled        : {:>5} / {}                    ║", schedule.entries.len(), classes.len());
    println!("╚══════════════════════════════════════════════════╝");

    if hard == 0 {
        println!("SUCCESS: Valid timetable generated!");
    } else {
        println!("Hard constraints still present.");
    }

    // Display summary
    print_schedule_summary(&schedule, &classes, &courses, &time_config);

    // Generate PDF
    let pdf_config = PdfConfig::default();
    let _ = generate_timetable_pdf(&schedule, &classes, &courses, &teachers, &rooms, &programs, &time_config, &pdf_config);

    println!("\n🎉 Done! Check timetable.pdf and schedule_output.json");
}

// ===================================================================
// DATA GENERATION
// ===================================================================

fn generate_stress_test_data() -> (Vec<Teacher>, Vec<Room>, Vec<Program>, Vec<Course>) {
    let teachers: Vec<Teacher> = (0..50)
        .map(|i| Teacher { id: i, name: format!("Prof. Scholar {}", i) })
        .collect();

    let rooms: Vec<Room> = (0..80)
        .map(|i| {
            let (name, room_type, capacity) = match i % 3 {
                0 => (format!("Lecture Hall {}", i), RoomType::Lecture, 150),
                1 => (format!("Lab {}", i), RoomType::Lab, 40),
                _ => (format!("Tutorial Room {}", i), RoomType::Tutorial, 30),
            };
            Room { id: i, name, capacity, room_type }
        })
        .collect();

    let programs: Vec<Program> = (0..100)
        .map(|i| Program {
            id: i,
            name: format!("Program {}", i),
            size: 25 + (i % 40) as u32,
            acronym: format!("P{}", i),
        })
        .collect();

    let courses: Vec<Course> = (0..150)
        .map(|i| Course {
            id: i,
            name: format!("Course {}", i),
            code: format!("CRS-{}", 100 + i),
            allowed_teachings: match i % 5 {
                0 => vec![
                    TeachingType::Lecture { required_sessions: 1 },
                    TeachingType::Tutorial { required_sessions: 1 },
                    TeachingType::Lab { required_sessions: 1 },
                ],
                1 | 2 => vec![
                    TeachingType::Lecture { required_sessions: 1 },
                    TeachingType::Lab { required_sessions: 1 },
                ],
                _ => vec![
                    TeachingType::Lecture { required_sessions: 2 },
                    TeachingType::Tutorial { required_sessions: 1 },
                ],
            },
            teacher_ids: vec![i % 50, (i + 7) % 50],
            program_ids: vec![i % 100],
        })
        .collect();

    (teachers, rooms, programs, courses)
}

fn generate_classes(courses: &[Course], rooms: &[Room]) -> Vec<Class> {
    let mut classes = Vec::new();
    let mut class_id = 0;

    let lecture_rooms: Vec<usize> = rooms
        .iter()
        .filter(|r| matches!(r.room_type, RoomType::Lecture))
        .map(|r| r.id)
        .collect();

    let lab_rooms: Vec<usize> = rooms
        .iter()
        .filter(|r| matches!(r.room_type, RoomType::Lab))
        .map(|r| r.id)
        .collect();

    let tutorial_rooms: Vec<usize> = rooms
        .iter()
        .filter(|r| matches!(r.room_type, RoomType::Tutorial))
        .map(|r| r.id)
        .collect();

    for course in courses {
        for &prog_id in &course.program_ids {
            for teaching in &course.allowed_teachings {
                let class_type = teaching.to_class_type();
                let duration_slots = match class_type {
                    ClassType::Lecture => 4,
                    _ => 2,
                };

                let allowed_rooms = match class_type {
                    ClassType::Lecture => lecture_rooms.clone(),
                    ClassType::Lab => lab_rooms.clone(),
                    ClassType::Tutorial => tutorial_rooms.clone(),
                };

                // Create exactly the required number of sessions
                for _ in 0..teaching.required_sessions() {
                    classes.push(Class {
                        id: class_id,
                        course_id: course.id,
                        class_type,
                        teacher_ids: course.teacher_ids.clone(),
                        program_ids: vec![prog_id],
                        allowed_room_ids: allowed_rooms.clone(),
                        duration_slots,
                    });
                    class_id += 1;
                }
            }
        }
    }

    classes
}