// // // main.rs — Entry point. Sets up sample data and runs the generator.

// // mod constraints;
// // mod display;
// // mod scheduler;
// // mod types;

// // use types::{Class, ClassType, program, Room, RoomType, Teacher};
// // use scheduler::{generate, SchedulerConfig};
// // use display::{print_full_schedule, print_program_schedule, print_teacher_schedule};

// // fn main() {
// //     // ─────────────────────────────────────────
// //     //  SAMPLE DATA
// //     //  In the future this will be loaded from JSON/database.
// //     //  For now we build it in code to test the algorithm.
// //     // ─────────────────────────────────────────

// //     let teachers = vec![
// //         Teacher { id: 0, name: "Dr. Amara".to_string() },
// //         Teacher { id: 1, name: "Prof. Jabir".to_string() },
// //         Teacher { id: 2, name: "Ms. Nkosi".to_string() },
// //     ];

// //     let rooms = vec![
// //         Room { id: 0, name: "LH-101".to_string(), capacity: 100, room_type: RoomType::Lecture },
// //         Room { id: 1, name: "LH-102".to_string(), capacity: 80,  room_type: RoomType::Lecture },
// //         Room { id: 2, name: "Lab-A".to_string(),  capacity: 40,  room_type: RoomType::Lab },
// //         Room { id: 3, name: "Lab-B".to_string(),  capacity: 40,  room_type: RoomType::Lab },
// //     ];

// //     let programs = vec![
// //         program { id: 0, name: "CS-Y1-A".to_string(), size: 35 },
// //         program { id: 1, name: "CS-Y1-B".to_string(), size: 30 },
// //         program { id: 2, name: "CS-Y2-A".to_string(), size: 28 },
// //     ];

// //     // Classes to be scheduled.
// //     // allowed_room_ids: which rooms this class can use
// //     // duration_slots: 2 = 1 hour, 4 = 2 hours (30-min slots)
// //     let classes = vec![
// //         // Data Structures — Lecture for Y1-A and Y1-B (can be in either lecture hall)
// //         Class {
// //             id: 0,
// //             Course: "Data Structures".to_string(),
// //             class_type: ClassType::Lecture,
// //             teacher_id: 0,
// //             program_ids: vec![0, 1],
// //             allowed_room_ids: vec![0, 1],
// //             duration_slots: 4, // 2 hours
// //         },
// //         // Data Structures — Lab for Y1-A (lab rooms only)
// //         Class {
// //             id: 1,
// //             Course: "Data Structures".to_string(),
// //             class_type: ClassType::Lab,
// //             teacher_id: 2,
// //             program_ids: vec![0],
// //             allowed_room_ids: vec![2, 3],
// //             duration_slots: 4,
// //         },
// //         // Data Structures — Lab for Y1-B
// //         Class {
// //             id: 2,
// //             Course: "Data Structures".to_string(),
// //             class_type: ClassType::Lab,
// //             teacher_id: 2,
// //             program_ids: vec![1],
// //             allowed_room_ids: vec![2, 3],
// //             duration_slots: 4,
// //         },
// //         // Algorithms — Lecture for Y2-A
// //         Class {
// //             id: 3,
// //             Course: "Algorithms".to_string(),
// //             class_type: ClassType::Lecture,
// //             teacher_id: 1,
// //             program_ids: vec![2],
// //             allowed_room_ids: vec![0, 1],
// //             duration_slots: 4,
// //         },
// //         // Algorithms — Exercise for Y2-A
// //         Class {
// //             id: 4,
// //             Course: "Algorithms".to_string(),
// //             class_type: ClassType::Tutorial,
// //             teacher_id: 1,
// //             program_ids: vec![2],
// //             allowed_room_ids: vec![0, 1],
// //             duration_slots: 2, // 1 hour
// //         },
// //         // Operating Systems — Lecture for Y2-A
// //         Class {
// //             id: 5,
// //             Course: "Operating Systems".to_string(),
// //             class_type: ClassType::Lecture,
// //             teacher_id: 0,
// //             program_ids: vec![2],
// //             allowed_room_ids: vec![0, 1],
// //             duration_slots: 4,
// //         },
// //         // Databases — Lecture for Y1-A
// //         Class {
// //             id: 6,
// //             Course: "Databases".to_string(),
// //             class_type: ClassType::Lecture,
// //             teacher_id: 1,
// //             program_ids: vec![0],
// //             allowed_room_ids: vec![0, 1],
// //             duration_slots: 4,
// //         },
// //         // Databases — Lab for Y1-A (30-min slot start = 9:30 AM example)
// //         Class {
// //             id: 7,
// //             Course: "Databases".to_string(),
// //             class_type: ClassType::Lab,
// //             teacher_id: 2,
// //             program_ids: vec![0],
// //             allowed_room_ids: vec![2, 3],
// //             duration_slots: 4,
// //         },
// //     ];

// //     // ─────────────────────────────────────────
// //     //  RUN THE GENERATOR
// //     // ─────────────────────────────────────────

// //     let config = SchedulerConfig::default();
// //     let schedule = generate(&classes, &rooms, config);

// //     // ─────────────────────────────────────────
// //     //  PRINT RESULTS
// //     // ─────────────────────────────────────────

// //     // Final cost summary
// //     let hard = constraints::hard_cost(&schedule, &classes);
// //     let soft = constraints::soft_cost(&schedule, &classes);
// //     println!("\n╔══════════════════════════════╗");
// //     println!("║  FINAL RESULTS               ║");
// //     println!("║  Hard constraint cost: {:>4}  ║", hard);
// //     println!("║  Soft constraint cost: {:>4}  ║", soft);
// //     println!("╚══════════════════════════════╝");

// //     if hard == 0 {
// //         println!("✅ Valid schedule — all hard constraints satisfied.\n");
// //     } else {
// //         println!("⚠️  Warning: {} hard constraint violation(s) remain.\n", hard);
// //     }

// //     // Full timetable
// //     print_full_schedule(&schedule, &classes, &teachers, &rooms, &programs);

// //     // Personalized views — this is how filtering by person works
// //     println!("\n{}", "═".repeat(70));
// //     println!("  PERSONALIZED VIEWS");
// //     println!("{}", "═".repeat(70));

// //     print_teacher_schedule(0, &schedule, &classes, &teachers, &rooms, &programs); // Dr. Amara
// //     print_program_schedule(0, &schedule, &classes, &teachers, &rooms, &programs);   // CS-Y1-A

// //     // Save the schedule as JSON (for later use with a server / PDF generator)
// //     let json = serde_json::to_string_pretty(&schedule).unwrap();
// //     std::fs::write("schedule_output.json", &json).unwrap();
// //     println!("\n📄 Schedule saved to schedule_output.json");
// // }


// // main.rs — Entry point. Sets up sample data and runs the generator.

// mod constraints;
// mod display;
// mod scheduler;
// mod types;

// use std::collections::HashMap;
// use types::{Class, ClassType, program, Room, RoomType, Course, Teacher, TeachingType};
// use scheduler::{generate, SchedulerConfig};
// use display::{print_full_schedule, print_program_schedule, print_teacher_schedule};

// fn main() {
//     // ─────────────────────────────────────────
//     //  SAMPLE DATA
//     //  In the future this will be loaded from JSON/database.
//     //  For now we build it in code to test the algorithm.
//     // ─────────────────────────────────────────

//     let teachers = vec![
//         Teacher { id: 0, name: "Dr. Amara".to_string() },
//         Teacher { id: 1, name: "Prof. Jabir".to_string() },
//         Teacher { id: 2, name: "Ms. Nkosi".to_string() },
//     ];

//     let rooms = vec![
//         Room { id: 0, name: "LH-101".to_string(), capacity: 100, room_type: RoomType::Lecture },
//         Room { id: 1, name: "LH-102".to_string(), capacity: 80,  room_type: RoomType::Lecture },
//         Room { id: 2, name: "Lab-A".to_string(),  capacity: 40,  room_type: RoomType::Lab },
//         Room { id: 3, name: "Lab-B".to_string(),  capacity: 40,  room_type: RoomType::Lab },
//     ];

//     let programs = vec![
//         program { id: 0, name: "CS-Y1-A".to_string(), size: 35 },
//         program { id: 1, name: "CS-Y1-B".to_string(), size: 30 },
//         program { id: 2, name: "CS-Y2-A".to_string(), size: 28 },
//     ];

//     // Define Courses first
//     let Courses = vec![
//         Course {
//             id: 0,
//             name: "Data Structures".to_string(),
//             code: "CS201".to_string(),
//             allowed_teachings: vec![
//                 TeachingType::Lecture,
//                 TeachingType::Lab,
//             ],
//         },
//         Course {
//             id: 1,
//             name: "Algorithms".to_string(),
//             code: "CS202".to_string(),
//             allowed_teachings: vec![
//                 TeachingType::Lecture,
//                 TeachingType::Tutorial,
//             ],
//         },
//         Course {
//             id: 2,
//             name: "Operating Systems".to_string(),
//             code: "CS301".to_string(),
//             allowed_teachings: vec![
//                 TeachingType::Lecture,
//             ],
//         },
//         Course {
//             id: 3,
//             name: "Databases".to_string(),
//             code: "CS203".to_string(),
//             allowed_teachings: vec![
//                 TeachingType::Lecture,
//                 TeachingType::Lab,
//             ],
//         },
//     ];

//     // Classes to be scheduled.
//     // Note: Lectures are 4 slots (2 hours), Labs/Tutorials are 2 slots (1 hour)
//     let classes = vec![
//         // Data Structures — Lecture for Y1-A and Y1-B
//         Class {
//             id: 0,
//             Course_id: 0,  // CS201
//             class_type: ClassType::Lecture,
//             teacher_id: 0,
//             program_ids: vec![0, 1],
//             allowed_room_ids: vec![0, 1],
//             duration_slots: 4, // 2 hours (Lecture standard)
//         },
//         // Data Structures — Lab for Y1-A
//         Class {
//             id: 1,
//             Course_id: 0,  // CS201
//             class_type: ClassType::Lab,
//             teacher_id: 2,
//             program_ids: vec![0],
//             allowed_room_ids: vec![2, 3],
//             duration_slots: 2, // 1 hour (Lab standard)
//         },
//         // Data Structures — Lab for Y1-B
//         Class {
//             id: 2,
//             Course_id: 0,  // CS201
//             class_type: ClassType::Lab,
//             teacher_id: 2,
//             program_ids: vec![1],
//             allowed_room_ids: vec![2, 3],
//             duration_slots: 2, // 1 hour (Lab standard)
//         },
//         // Algorithms — Lecture for Y2-A
//         Class {
//             id: 3,
//             Course_id: 1,  // CS202
//             class_type: ClassType::Lecture,
//             teacher_id: 1,
//             program_ids: vec![2],
//             allowed_room_ids: vec![0, 1],
//             duration_slots: 4, // 2 hours (Lecture standard)
//         },
//         // Algorithms — Tutorial for Y2-A
//         Class {
//             id: 4,
//             Course_id: 1,  // CS202
//             class_type: ClassType::Tutorial,  // Maps to TeachingType::Tutorial
//             teacher_id: 1,
//             program_ids: vec![2],
//             allowed_room_ids: vec![0, 1],
//             duration_slots: 2, // 1 hour (Tutorial standard)
//         },
//         // Operating Systems — Lecture for Y2-A
//         Class {
//             id: 5,
//             Course_id: 2,  // CS301
//             class_type: ClassType::Lecture,
//             teacher_id: 0,
//             program_ids: vec![2],
//             allowed_room_ids: vec![0, 1],
//             duration_slots: 4, // 2 hours (Lecture standard)
//         },
//         // Databases — Lecture for Y1-A
//         Class {
//             id: 6,
//             Course_id: 3,  // CS203
//             class_type: ClassType::Lecture,
//             teacher_id: 1,
//             program_ids: vec![0],
//             allowed_room_ids: vec![0, 1],
//             duration_slots: 4, // 2 hours (Lecture standard)
//         },
//         // Databases — Lab for Y1-A
//         Class {
//             id: 7,
//             Course_id: 3,  // CS203
//             class_type: ClassType::Lab,
//             teacher_id: 2,
//             program_ids: vec![0],
//             allowed_room_ids: vec![2, 3],
//             duration_slots: 2, // 1 hour (Lab standard)
//         },
//     ];

//     // ─────────────────────────────────────────
//     //  RUN THE GENERATOR
//     // ─────────────────────────────────────────

//     let config = SchedulerConfig::default();
//     let schedule = generate(&classes, &rooms, config);

//     // ─────────────────────────────────────────
//     //  PRINT RESULTS
//     // ─────────────────────────────────────────

//     // Final cost summary
//     let hard = constraints::hard_cost(&schedule, &classes);
//     let soft = constraints::soft_cost(&schedule, &classes);
//     println!("\n╔══════════════════════════════╗");
//     println!("║  FINAL RESULTS               ║");
//     println!("║  Hard constraint cost: {:>4}  ║", hard);
//     println!("║  Soft constraint cost: {:>4}  ║", soft);
//     println!("╚══════════════════════════════╝");

//     if hard == 0 {
//         println!("✅ Valid schedule — all hard constraints satisfied.\n");
//     } else {
//         println!("⚠️  Warning: {} hard constraint violation(s) remain.\n", hard);
//     }

//     // Full timetable
//     print_full_schedule(&schedule, &classes, &Courses, &teachers, &rooms, &programs);

//     // Personalized views — this is how filtering by person works
//     println!("\n{}", "═".repeat(70));
//     println!("  PERSONALIZED VIEWS");
//     println!("{}", "═".repeat(70));

//     print_teacher_schedule(0, &schedule, &classes, &Courses, &teachers, &rooms, &programs); // Dr. Amara
//     print_program_schedule(0, &schedule, &classes, &Courses, &teachers, &rooms, &programs);   // CS-Y1-A

//     // Save the schedule as JSON (for later use with a server / PDF generator)
//     let json = serde_json::to_string_pretty(&schedule).unwrap();
//     std::fs::write("schedule_output.json", &json).unwrap();
//     println!("\n📄 Schedule saved to schedule_output.json");
// }


// main.rs — Enhanced university-scale test data

mod constraints;
mod display;
mod scheduler;
mod types;
mod pdf;

use std::collections::HashMap;
use types::{Class, ClassType, Program, Room, RoomType, Course, Teacher, TeachingType};
use scheduler::{generate, SchedulerConfig};
use display::{print_full_schedule, print_program_schedule, print_teacher_schedule};
use pdf::{generate_timetable_pdf, PdfConfig};

fn main() {
    println!("🎓 UNIVERSITY TIMETABLE GENERATOR");
    // println!("=" .repeat(70)"");
    
    // ─────────────────────────────────────────
    //  TEACHERS (20 faculty members)
    // ─────────────────────────────────────────
    let teachers = vec![
        // Computer Science Department
        Teacher { id: 0, name: "Dr. Alan Turing".to_string() },
        Teacher { id: 1, name: "Prof. Ada Lovelace".to_string() },
        Teacher { id: 2, name: "Dr. Donald Knuth".to_string() },
        Teacher { id: 3, name: "Prof. Grace Hopper".to_string() },
        Teacher { id: 4, name: "Dr. Tim Berners-Lee".to_string() },
        
        // Mathematics Department
        Teacher { id: 5, name: "Prof. Katherine Johnson".to_string() },
        Teacher { id: 6, name: "Dr. John Nash".to_string() },
        Teacher { id: 7, name: "Prof. Emmy Noether".to_string() },
        
        // Physics Department
        Teacher { id: 8, name: "Dr. Marie Curie".to_string() },
        Teacher { id: 9, name: "Prof. Richard Feynman".to_string() },
        Teacher { id: 10, name: "Dr. Albert Einstein".to_string() },
        
        // Engineering Department
        Teacher { id: 11, name: "Prof. Nikola Tesla".to_string() },
        Teacher { id: 12, name: "Dr. Elon Musk".to_string() },
        Teacher { id: 13, name: "Prof. James Watt".to_string() },
        
        // Business School
        Teacher { id: 14, name: "Dr. Peter Drucker".to_string() },
        Teacher { id: 15, name: "Prof. Clayton Christensen".to_string() },
        
        // Humanities
        Teacher { id: 16, name: "Dr. Noam Chomsky".to_string() },
        Teacher { id: 17, name: "Prof. Martha Nussbaum".to_string() },
        
        // Additional CS
        Teacher { id: 18, name: "Dr. Barbara Liskov".to_string() },
        Teacher { id: 19, name: "Prof. Edsger Dijkstra".to_string() },
    ];

    // ─────────────────────────────────────────
    //  ROOMS (25 rooms across campus)
    // ─────────────────────────────────────────
    let rooms = vec![
        // Large Lecture Halls (capacity 150-200)
        Room { id: 0, name: "Science Hall A".to_string(), capacity: 200, room_type: RoomType::Lecture },
        Room { id: 1, name: "Science Hall B".to_string(), capacity: 180, room_type: RoomType::Lecture },
        Room { id: 2, name: "Humanities Theatre".to_string(), capacity: 150, room_type: RoomType::Lecture },
        Room { id: 3, name: "Engineering Auditorium".to_string(), capacity: 160, room_type: RoomType::Lecture },
        
        // Medium Lecture Rooms (capacity 60-100)
        Room { id: 4, name: "CS Building 101".to_string(), capacity: 80, room_type: RoomType::Lecture },
        Room { id: 5, name: "CS Building 102".to_string(), capacity: 75, room_type: RoomType::Lecture },
        Room { id: 6, name: "Math Building 201".to_string(), capacity: 70, room_type: RoomType::Lecture },
        Room { id: 7, name: "Physics Building 101".to_string(), capacity: 65, room_type: RoomType::Lecture },
        Room { id: 8, name: "Business School 301".to_string(), capacity: 90, room_type: RoomType::Lecture },
        
        // Computer Labs (capacity 30-40)
        Room { id: 9, name: "CS Lab 1".to_string(), capacity: 35, room_type: RoomType::Lab },
        Room { id: 10, name: "CS Lab 2".to_string(), capacity: 35, room_type: RoomType::Lab },
        Room { id: 11, name: "CS Lab 3".to_string(), capacity: 40, room_type: RoomType::Lab },
        Room { id: 12, name: "Engineering Lab".to_string(), capacity: 30, room_type: RoomType::Lab },
        Room { id: 13, name: "Physics Lab".to_string(), capacity: 32, room_type: RoomType::Lab },
        
        // Tutorial Rooms (capacity 20-30)
        Room { id: 14, name: "Tutorial Room 1".to_string(), capacity: 25, room_type: RoomType::Tutorial },
        Room { id: 15, name: "Tutorial Room 2".to_string(), capacity: 25, room_type: RoomType::Tutorial },
        Room { id: 16, name: "Tutorial Room 3".to_string(), capacity: 30, room_type: RoomType::Tutorial },
        Room { id: 17, name: "Tutorial Room 4".to_string(), capacity: 28, room_type: RoomType::Tutorial },
        Room { id: 18, name: "Seminar Room A".to_string(), capacity: 20, room_type: RoomType::Tutorial },
        Room { id: 19, name: "Seminar Room B".to_string(), capacity: 22, room_type: RoomType::Tutorial },
        
        // Additional Labs
        Room { id: 20, name: "Electronics Lab".to_string(), capacity: 35, room_type: RoomType::Lab },
        Room { id: 21, name: "Robotics Lab".to_string(), capacity: 30, room_type: RoomType::Lab },
        Room { id: 22, name: "Data Science Lab".to_string(), capacity: 40, room_type: RoomType::Lab },
        
        // Additional Lecture Halls
        Room { id: 23, name: "New Hall 101".to_string(), capacity: 120, room_type: RoomType::Lecture },
        Room { id: 24, name: "New Hall 102".to_string(), capacity: 110, room_type: RoomType::Lecture },
    ];

    // ─────────────────────────────────────────
    //  STUDENT programS (15 programs across years/departments)
    // ─────────────────────────────────────────
    let programs = vec![
        // Computer Science
        Program { id: 0, name: "CS Year 1 - Section A".to_string(), size: 45 },
        Program { id: 1, name: "CS Year 1 - Section B".to_string(), size: 42 },
        Program { id: 2, name: "CS Year 2 - Section A".to_string(), size: 38 },
        Program { id: 3, name: "CS Year 2 - Section B".to_string(), size: 35 },
        Program { id: 4, name: "CS Year 3 - Section A".to_string(), size: 32 },
        Program { id: 5, name: "CS Year 3 - Section B".to_string(), size: 30 },
        
        // Mathematics
        Program { id: 6, name: "Math Year 1".to_string(), size: 40 },
        Program { id: 7, name: "Math Year 2".to_string(), size: 35 },
        Program { id: 8, name: "Math Year 3".to_string(), size: 28 },
        
        // Physics
        Program { id: 9, name: "Physics Year 1".to_string(), size: 38 },
        Program { id: 10, name: "Physics Year 2".to_string(), size: 32 },
        Program { id: 11, name: "Physics Year 3".to_string(), size: 25 },
        
        // Engineering
        Program { id: 12, name: "Engineering Year 1".to_string(), size: 50 },
        Program { id: 13, name: "Engineering Year 2".to_string(), size: 45 },
        Program { id: 14, name: "Engineering Year 3".to_string(), size: 40 },
    ];

    // ─────────────────────────────────────────
    //  CourseS (25 Courses across departments)
    // ─────────────────────────────────────────
    let courses = vec![
        // Computer Science Core
        Course { id: 0, name: "Programming Fundamentals".to_string(), code: "CS101".to_string(), allowed_teachings: vec![TeachingType::Lecture, TeachingType::Lab] },
        Course { id: 1, name: "Data Structures & Algorithms".to_string(), code: "CS201".to_string(), allowed_teachings: vec![TeachingType::Lecture, TeachingType::Tutorial, TeachingType::Lab] },
        Course { id: 2, name: "Database Systems".to_string(), code: "CS202".to_string(), allowed_teachings: vec![TeachingType::Lecture, TeachingType::Lab] },
        Course { id: 3, name: "Operating Systems".to_string(), code: "CS301".to_string(), allowed_teachings: vec![TeachingType::Lecture, TeachingType::Lab] },
        Course { id: 4, name: "Computer Networks".to_string(), code: "CS302".to_string(), allowed_teachings: vec![TeachingType::Lecture, TeachingType::Lab] },
        Course { id: 5, name: "Artificial Intelligence".to_string(), code: "CS401".to_string(), allowed_teachings: vec![TeachingType::Lecture, TeachingType::Lab] },
        
        // Mathematics
        Course { id: 6, name: "Calculus I".to_string(), code: "MATH101".to_string(), allowed_teachings: vec![TeachingType::Lecture, TeachingType::Tutorial] },
        Course { id: 7, name: "Linear Algebra".to_string(), code: "MATH201".to_string(), allowed_teachings: vec![TeachingType::Lecture, TeachingType::Tutorial] },
        Course { id: 8, name: "Discrete Mathematics".to_string(), code: "MATH202".to_string(), allowed_teachings: vec![TeachingType::Lecture, TeachingType::Tutorial] },
        Course { id: 9, name: "Probability & Statistics".to_string(), code: "MATH301".to_string(), allowed_teachings: vec![TeachingType::Lecture, TeachingType::Tutorial] },
        
        // Physics
        Course { id: 10, name: "Classical Mechanics".to_string(), code: "PHY101".to_string(), allowed_teachings: vec![TeachingType::Lecture, TeachingType::Lab] },
        Course { id: 11, name: "Electromagnetism".to_string(), code: "PHY201".to_string(), allowed_teachings: vec![TeachingType::Lecture, TeachingType::Lab] },
        Course { id: 12, name: "Quantum Mechanics".to_string(), code: "PHY301".to_string(), allowed_teachings: vec![TeachingType::Lecture, TeachingType::Tutorial] },
        
        // Engineering
        Course { id: 13, name: "Circuit Analysis".to_string(), code: "ENG101".to_string(), allowed_teachings: vec![TeachingType::Lecture, TeachingType::Lab] },
        Course { id: 14, name: "Thermodynamics".to_string(), code: "ENG201".to_string(), allowed_teachings: vec![TeachingType::Lecture, TeachingType::Lab] },
        Course { id: 15, name: "Fluid Mechanics".to_string(), code: "ENG202".to_string(), allowed_teachings: vec![TeachingType::Lecture, TeachingType::Tutorial] },
        
        // Business
        Course { id: 16, name: "Principles of Management".to_string(), code: "BUS101".to_string(), allowed_teachings: vec![TeachingType::Lecture] },
        Course { id: 17, name: "Marketing Strategy".to_string(), code: "BUS201".to_string(), allowed_teachings: vec![TeachingType::Lecture, TeachingType::Tutorial] },
        Course { id: 18, name: "Financial Accounting".to_string(), code: "BUS202".to_string(), allowed_teachings: vec![TeachingType::Lecture, TeachingType::Tutorial] },
        
        // Humanities
        Course { id: 19, name: "Philosophy of Science".to_string(), code: "HUM101".to_string(), allowed_teachings: vec![TeachingType::Lecture] },
        Course { id: 20, name: "Academic Writing".to_string(), code: "HUM102".to_string(), allowed_teachings: vec![TeachingType::Lecture, TeachingType::Tutorial] },
        
        // Cross-disciplinary
        Course { id: 21, name: "Computational Physics".to_string(), code: "PHY-CS401".to_string(), allowed_teachings: vec![TeachingType::Lecture, TeachingType::Lab] },
        Course { id: 22, name: "Data Science".to_string(), code: "CS-MATH401".to_string(), allowed_teachings: vec![TeachingType::Lecture, TeachingType::Lab] },
        Course { id: 23, name: "Robotics".to_string(), code: "ENG-CS401".to_string(), allowed_teachings: vec![TeachingType::Lecture, TeachingType::Lab] },
        Course { id: 24, name: "Technical Writing".to_string(), code: "ENG-HUM201".to_string(), allowed_teachings: vec![TeachingType::Lecture, TeachingType::Tutorial] },
    ];

    // ─────────────────────────────────────────
    //  CLASSES (60+ classes to stress the scheduler)
    // ─────────────────────────────────────────
    let mut classes = vec![];

    // Helper function to add classes easily
    fn add_class(
        classes: &mut Vec<Class>,
        id: usize,
        course_id: usize,
        class_type: ClassType,
        teacher_id: usize,
        program_ids: Vec<usize>,
        allowed_room_ids: Vec<usize>,
    ) {
        let duration = match class_type {
            ClassType::Lecture => 4,  // 2 hours
            ClassType::Tutorial => 2, // 1 hour
            ClassType::Lab => 2,      // 1 hour
        };
        
        classes.push(Class {
            id,
            course_id,
            class_type,
            teacher_id,
            program_ids,
            allowed_room_ids,
            duration_slots: duration,
        });
    }

    // CS Year 1 Classes
    add_class(&mut classes, 0, 0, ClassType::Lecture, 0, vec![0, 1], vec![0, 1, 4, 5]);
    add_class(&mut classes, 1, 0, ClassType::Lab, 2, vec![0], vec![9, 10]);
    add_class(&mut classes, 2, 0, ClassType::Lab, 2, vec![1], vec![9, 10]);
    
    // CS Year 2 Classes
    add_class(&mut classes, 3, 1, ClassType::Lecture, 1, vec![2, 3], vec![0, 1, 4, 5]);
    add_class(&mut classes, 4, 1, ClassType::Tutorial, 1, vec![2], vec![14, 15, 16]);
    add_class(&mut classes, 5, 1, ClassType::Tutorial, 1, vec![3], vec![14, 15, 16]);
    add_class(&mut classes, 6, 1, ClassType::Lab, 2, vec![2], vec![9, 10, 11]);
    add_class(&mut classes, 7, 1, ClassType::Lab, 2, vec![3], vec![9, 10, 11]);
    
    add_class(&mut classes, 8, 2, ClassType::Lecture, 3, vec![2, 3], vec![0, 1, 4, 5]);
    add_class(&mut classes, 9, 2, ClassType::Lab, 3, vec![2], vec![9, 10, 22]);
    add_class(&mut classes, 10, 2, ClassType::Lab, 3, vec![3], vec![9, 10, 22]);
    
    add_class(&mut classes, 11, 3, ClassType::Lecture, 4, vec![2, 3], vec![0, 1, 4, 5]);
    add_class(&mut classes, 12, 3, ClassType::Lab, 4, vec![2], vec![9, 10, 11]);
    add_class(&mut classes, 13, 3, ClassType::Lab, 4, vec![3], vec![9, 10, 11]);
    
    // CS Year 3 Classes
    add_class(&mut classes, 14, 4, ClassType::Lecture, 18, vec![4, 5], vec![0, 1, 3, 23]);
    add_class(&mut classes, 15, 4, ClassType::Lab, 18, vec![4], vec![11, 22]);
    add_class(&mut classes, 16, 4, ClassType::Lab, 18, vec![5], vec![11, 22]);
    
    add_class(&mut classes, 17, 5, ClassType::Lecture, 19, vec![4, 5], vec![0, 1, 3, 23]);
    add_class(&mut classes, 18, 5, ClassType::Lab, 19, vec![4], vec![11, 22]);
    add_class(&mut classes, 19, 5, ClassType::Lab, 19, vec![5], vec![11, 22]);
    
    // Math Classes
    add_class(&mut classes, 20, 6, ClassType::Lecture, 5, vec![6], vec![0, 1, 2, 6]);
    add_class(&mut classes, 21, 6, ClassType::Tutorial, 5, vec![6], vec![14, 15, 16, 17]);
    
    add_class(&mut classes, 22, 7, ClassType::Lecture, 6, vec![6, 7], vec![0, 1, 6]);
    add_class(&mut classes, 23, 7, ClassType::Tutorial, 6, vec![6], vec![14, 15]);
    add_class(&mut classes, 24, 7, ClassType::Tutorial, 6, vec![7], vec![14, 15]);
    
    add_class(&mut classes, 25, 8, ClassType::Lecture, 7, vec![7], vec![0, 1, 6]);
    add_class(&mut classes, 26, 8, ClassType::Tutorial, 7, vec![7], vec![14, 15, 16]);
    
    add_class(&mut classes, 27, 9, ClassType::Lecture, 7, vec![6, 7, 8], vec![0, 1, 2, 6]);
    add_class(&mut classes, 28, 9, ClassType::Tutorial, 7, vec![6], vec![16, 17]);
    add_class(&mut classes, 29, 9, ClassType::Tutorial, 7, vec![7], vec![16, 17]);
    add_class(&mut classes, 30, 9, ClassType::Tutorial, 7, vec![8], vec![16, 17]);
    
    // Physics Classes
    add_class(&mut classes, 31, 10, ClassType::Lecture, 8, vec![9], vec![0, 1, 7]);
    add_class(&mut classes, 32, 10, ClassType::Lab, 8, vec![9], vec![13, 20]);
    
    add_class(&mut classes, 33, 11, ClassType::Lecture, 9, vec![9, 10], vec![0, 1, 7]);
    add_class(&mut classes, 34, 11, ClassType::Lab, 9, vec![9], vec![13, 20]);
    add_class(&mut classes, 35, 11, ClassType::Lab, 9, vec![10], vec![13, 20]);
    
    add_class(&mut classes, 36, 12, ClassType::Lecture, 10, vec![10, 11], vec![0, 1, 7]);
    add_class(&mut classes, 37, 12, ClassType::Tutorial, 10, vec![10], vec![14, 15]);
    add_class(&mut classes, 38, 12, ClassType::Tutorial, 10, vec![11], vec![14, 15]);
    
    // Engineering Classes
    add_class(&mut classes, 39, 13, ClassType::Lecture, 11, vec![12], vec![0, 1, 3, 24]);
    add_class(&mut classes, 40, 13, ClassType::Lab, 11, vec![12], vec![12, 20]);
    
    add_class(&mut classes, 41, 14, ClassType::Lecture, 12, vec![12, 13], vec![0, 1, 3]);
    add_class(&mut classes, 42, 14, ClassType::Lab, 12, vec![12], vec![12, 21]);
    add_class(&mut classes, 43, 14, ClassType::Lab, 12, vec![13], vec![12, 21]);
    
    add_class(&mut classes, 44, 15, ClassType::Lecture, 13, vec![13, 14], vec![0, 1, 3]);
    add_class(&mut classes, 45, 15, ClassType::Tutorial, 13, vec![13], vec![16, 17]);
    add_class(&mut classes, 46, 15, ClassType::Tutorial, 13, vec![14], vec![16, 17]);
    
    // Business Classes
    add_class(&mut classes, 47, 16, ClassType::Lecture, 14, vec![0, 1, 2, 3], vec![2, 8]);
    add_class(&mut classes, 48, 17, ClassType::Lecture, 14, vec![2, 3, 4], vec![2, 8]);
    add_class(&mut classes, 49, 17, ClassType::Tutorial, 14, vec![2], vec![18, 19]);
    add_class(&mut classes, 50, 17, ClassType::Tutorial, 14, vec![3], vec![18, 19]);
    
    add_class(&mut classes, 51, 18, ClassType::Lecture, 15, vec![4, 5], vec![2, 8]);
    add_class(&mut classes, 52, 18, ClassType::Tutorial, 15, vec![4], vec![18, 19]);
    add_class(&mut classes, 53, 18, ClassType::Tutorial, 15, vec![5], vec![18, 19]);
    
    // Humanities
    add_class(&mut classes, 54, 19, ClassType::Lecture, 16, vec![0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14], vec![2]);
    add_class(&mut classes, 55, 20, ClassType::Lecture, 17, vec![0, 1, 2, 3], vec![2, 8]);
    add_class(&mut classes, 56, 20, ClassType::Tutorial, 17, vec![0], vec![18, 19]);
    add_class(&mut classes, 57, 20, ClassType::Tutorial, 17, vec![1], vec![18, 19]);
    add_class(&mut classes, 58, 20, ClassType::Tutorial, 17, vec![2], vec![18, 19]);
    add_class(&mut classes, 59, 20, ClassType::Tutorial, 17, vec![3], vec![18, 19]);
    
    // Cross-disciplinary
    add_class(&mut classes, 60, 21, ClassType::Lecture, 10, vec![4, 5, 10], vec![0, 1, 7]);
    add_class(&mut classes, 61, 21, ClassType::Lab, 10, vec![4], vec![13, 22]);
    add_class(&mut classes, 62, 21, ClassType::Lab, 10, vec![5], vec![13, 22]);
    
    add_class(&mut classes, 63, 22, ClassType::Lecture, 1, vec![2, 3, 7], vec![0, 1, 4]);
    add_class(&mut classes, 64, 22, ClassType::Lab, 1, vec![2], vec![11, 22]);
    add_class(&mut classes, 65, 22, ClassType::Lab, 1, vec![3], vec![11, 22]);
    
    add_class(&mut classes, 66, 23, ClassType::Lecture, 11, vec![4, 5, 13], vec![0, 1, 3]);
    add_class(&mut classes, 67, 23, ClassType::Lab, 11, vec![4], vec![12, 21]);
    add_class(&mut classes, 68, 23, ClassType::Lab, 11, vec![5], vec![12, 21]);
    
    add_class(&mut classes, 69, 24, ClassType::Lecture, 17, vec![13, 14], vec![2, 8]);
    add_class(&mut classes, 70, 24, ClassType::Tutorial, 17, vec![13], vec![18, 19]);
    add_class(&mut classes, 71, 24, ClassType::Tutorial, 17, vec![14], vec![18, 19]);

    println!("\n📊 DATASET STATISTICS:");
    println!("   • Teachers: {}", teachers.len());
    println!("   • Rooms: {}", rooms.len());
    println!("   • Student programs: {}", programs.len());
    println!("   • Courses: {}", courses.len());
    println!("   • Classes to schedule: {}", classes.len());
    
    let total_teaching_hours: u32 = classes.iter().map(|c| c.duration_slots as u32).sum();
    let available_slots = types::TOTAL_SLOTS as u32 * rooms.len() as u32;
    println!("   • Total teaching hours: {} slots ({} hours)", total_teaching_hours, total_teaching_hours / 2);
    println!("   • Available capacity: {} slots ({} hours)", available_slots, available_slots / 2);
    println!("   • Utilization: {:.1}%", (total_teaching_hours as f64 / available_slots as f64) * 100.0);
    
    // ─────────────────────────────────────────
    //  RUN THE GENERATOR WITH MORE ITERATIONS FOR STRESS TEST
    // ─────────────────────────────────────────
    
    let config = SchedulerConfig {
        phase1_max_iterations: 50_000,  // Increased for larger dataset
        phase1_max_stagnation: 500,
        phase2_iterations: 10_000,
        phase2_initial_temperature: 1.0,  // Higher temp for more exploration
        phase2_cooling_rate: 0.998,
    };

    println!("\n🚀 Starting scheduler with aggressive settings...");
    let schedule = generate(&classes, &rooms, &programs,config);
    

       // Generate PDF with all views
    let pdf_config = PdfConfig {
        title: "University Timetable".to_string(),
        institution_name: "University of Technology".to_string(),
        academic_year: "2024-2025".to_string(),
        semester: "Fall Semester".to_string(),
        include_teacher_views: true,
        include_group_views: true,
        include_room_utilization: true,
        include_program_views: true,
    };

       match generate_timetable_pdf(
        &schedule,
        &classes,
        &courses,
        &teachers,
        &rooms,
        &programs,
        &pdf_config,
    ) {
        Ok(output) => println!("📄 Output: {}", output),
        Err(e) => eprintln!("❌ PDF generation failed: {}", e),
    }
    
    
    // ─────────────────────────────────────────
    //  PRINT RESULTS
    // ─────────────────────────────────────────
    
    let hard = constraints::hard_cost(&schedule, &classes);
    let soft = constraints::soft_cost(&schedule, &classes, &rooms, &programs);
    
    println!("\n╔══════════════════════════════════════════════════╗");
    println!("║  FINAL RESULTS                                   ║");
    println!("╠══════════════════════════════════════════════════╣");
    println!("║  Hard constraint cost: {:>4} (should be 0)        ║", hard);
    println!("║  Soft constraint cost: {:>4}                     ║", soft);
    println!("║  Classes scheduled: {:>4} / {}                   ║", schedule.entries.len(), classes.len());
    println!("╚══════════════════════════════════════════════════╝");
    
    if hard == 0 {
        println!("✅ VALID SCHEDULE! All hard constraints satisfied.\n");
    } else {
        println!("⚠️  WARNING: {} hard constraint violations remain.\n", hard);
    }
    
    // Print a subset of the schedule to see results
    println!("{}", "═".repeat(80));
    println!("  FULL TIMETABLE (First 20 entries shown)");
    println!("{}", "═".repeat(80));
    
    // Print first 20 entries to avoid overwhelming output
    let day_names = ["Monday", "Tuesday", "Wednesday", "Thursday", "Friday"];
    let mut entries_shown = 0;
    
    for (day_idx, day_name) in day_names.iter().enumerate() {
        let day_entries: Vec<_> = schedule
            .entries
            .iter()
            .filter(|e| (e.start_slot / types::SLOTS_PER_DAY) as usize == day_idx)
            .collect();
        
        if day_entries.is_empty() || entries_shown >= 20 {
            continue;
        }
        
        println!("\n── {} ──", day_name);
        let mut sorted = day_entries.clone();
        sorted.sort_by_key(|e| e.start_slot);
        
        for entry in sorted.iter().take(20 - entries_shown) {
            let class = &classes[entry.class_id];
            let course = &courses[class.course_id];
            let teacher = &teachers[class.teacher_id];
            let room = &rooms[entry.room_id];
            
            let (_, start_time) = types::slot_to_day_time(entry.start_slot);
            let end_slot = entry.start_slot + class.duration_slots;
            let (_, end_time) = types::slot_to_day_time(end_slot);
            
            let duration_hours = class.duration_slots as f32 / 2.0;
            
            println!(
                "  {:5} – {:5} ({:3.1}h) | {:12} | {:8} | {:12} | {}",
                start_time,
                end_time,
                duration_hours,
                course.code,
                format!("{:?}", class.class_type),
                teacher.name.split_whitespace().last().unwrap_or(&teacher.name),
                room.name
            );
            entries_shown += 1;
            
            if entries_shown >= 20 {
                break;
            }
        }
        
        if entries_shown >= 20 {
            println!("\n  ... and {} more classes scheduled", schedule.entries.len() - 20);
            break;
        }
    }
    
    // Save full schedule to file
    let json = serde_json::to_string_pretty(&schedule).unwrap();
    std::fs::write("schedule_output_full.json", &json).unwrap();
    println!("\n📄 Full schedule saved to schedule_output_full.json");
    
    // Print some statistics
    println!("\n📈 SCHEDULE STATISTICS:");
    println!("   • Total scheduled entries: {}", schedule.entries.len());
    
    // Count classes per day
    for (day_idx, day_name) in day_names.iter().enumerate() {
        let count = schedule
            .entries
            .iter()
            .filter(|e| (e.start_slot / types::SLOTS_PER_DAY) as usize == day_idx)
            .count();
        println!("   • {}: {} classes", day_name, count);
    }
    
    // Count classes per room type
    let mut lecture_count = 0;
    let mut lab_count = 0;
    let mut tutorial_count = 0;
    
    for entry in &schedule.entries {
        let room = &rooms[entry.room_id];
        match room.room_type {
            RoomType::Lecture => lecture_count += 1,
            RoomType::Lab => lab_count += 1,
            RoomType::Tutorial => tutorial_count += 1,
        }
    }
    
    println!("   • Room utilization:");
    println!("     - Lecture halls: {} classes", lecture_count);
    println!("     - Labs: {} classes", lab_count);
    println!("     - Tutorial rooms: {} classes", tutorial_count);
    
    // Check teacher workload
    let mut teacher_loads = vec![0; teachers.len()];
    for entry in &schedule.entries {
        let class = &classes[entry.class_id];
        teacher_loads[class.teacher_id] += 1;
    }
    
    println!("   • Top 5 busiest teachers:");
    
    // Alternative: Use copied() to get owned values
let mut teacher_loads_vec: Vec<(usize, usize)> = teacher_loads
    .iter()
    .copied()
    .enumerate()
    .collect();
teacher_loads_vec.sort_by(|a, b| b.1.cmp(&a.1));
for (teacher_id, load) in teacher_loads_vec.iter().take(5) {
    if *load > 0 {
        println!("     - {}: {} classes", teachers[*teacher_id].name, load);
    }
}
}