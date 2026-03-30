// pdf.rs — PDF generation using HTML/CSS + wkhtmltopdf
//
// Generates beautiful timetable PDFs with multiple views:
// - Full weekly timetable (matrix view)
// - Teacher-specific timetables
// - program-specific timetables  
// - Room utilization reports
// - course schedules

use crate::types::{Class, Course, Program, Room, SLOTS_PER_DAY, Schedule, ScheduledEntry, Teacher, slot_to_day_time, slot_to_time};
use std::fs::File;
use std::io::Write;
use std::process::Command;
use std::path::Path;

/// Configuration for PDF generation
pub struct PdfConfig {
    pub title: String,
    pub institution_name: String,
    pub academic_year: String,
    pub semester: String,
    pub include_teacher_views: bool,
    pub include_program_views: bool,
    pub include_room_utilization: bool,
    pub(crate) include_group_views: bool,
}

impl Default for PdfConfig {
    fn default() -> Self {
        PdfConfig {
            title: "University Timetable".to_string(),
            institution_name: "University of Technology".to_string(),
            academic_year: "2024-2025".to_string(),
            semester: "Fall Semester".to_string(),
            include_teacher_views: true,
            include_program_views: true,
            include_room_utilization: true,
            include_group_views: true,
        }
    }
}

/// Main PDF generation function
pub fn generate_timetable_pdf(
    schedule: &Schedule,
    classes: &[Class],
    courses: &[Course],
    teachers: &[Teacher],
    rooms: &[Room],
    programs: &[Program],
    config: &PdfConfig,
) -> Result<String, Box<dyn std::error::Error>> {
    
    println!("📄 Generating PDF timetable...");
    
    let mut html = String::new();
    
    // Build HTML document
    html.push_str(&build_html_header(config));
    html.push_str(&build_css_styles());
    html.push_str("<body>");
    
    // Cover page
    html.push_str(&build_cover_page(config));
    
    // Table of contents
    html.push_str(&build_table_of_contents());
    
    // Main full timetable
    html.push_str(&build_full_timetable(schedule, classes, courses, teachers, rooms, programs));
    
    // Teacher-specific timetables
    if config.include_teacher_views {
        html.push_str(&build_teacher_timetables(schedule, classes, courses, teachers, rooms, programs));
    }
    
    // program-specific timetables
    if config.include_program_views {
        html.push_str(&build_program_timetables(schedule, classes, courses, teachers, rooms, programs));
    }
    
    // Room utilization report
    if config.include_room_utilization {
        html.push_str(&build_room_utilization_report(schedule, classes, rooms, programs));
    }
    
    // Statistics summary
    html.push_str(&build_statistics_summary(schedule, classes, teachers, rooms, programs));
    
    // course index
    html.push_str(&build_course_index(courses));
    
    html.push_str("</body></html>");
    
    // Save HTML file
    let html_path = "timetable.html";
    let mut file = File::create(html_path)?;
    file.write_all(html.as_bytes())?;
    println!("✅ HTML generated: {}", html_path);
    
    // Try to convert to PDF using wkhtmltopdf
    let pdf_path = "timetable.pdf";
    match convert_to_pdf(html_path, pdf_path) {
        Ok(_) => Ok(pdf_path.to_string()),
        Err(e) => {
            eprintln!("⚠️  Could not convert to PDF: {}", e);
            eprintln!("   You can open {} in a browser and print to PDF manually", html_path);
            Ok(html_path.to_string())
        }
    }
}

fn build_html_header(config: &PdfConfig) -> String {
    format!(
        r#"<!DOCTYPE html>
<html lang="en">
<head>
    <meta charset="UTF-8">
    <meta name="viewport" content="width=device-width, initial-scale=1.0">
    <title>{} - {}</title>
</head>"#,
        config.institution_name, config.title
    )
}

fn build_css_styles() -> String {
    r#"
<style>
    /* Reset and base styles */
    * {
        margin: 0;
        padding: 0;
        box-sizing: border-box;
    }
    
    body {
        font-family: 'Segoe UI', 'Roboto', 'Helvetica Neue', sans-serif;
        background: #f5f5f5;
        padding: 20px;
        color: #2c3e50;
    }
    
    /* Page container for printing */
    .page {
        background: white;
        margin: 0 auto 30px auto;
        padding: 40px;
        max-width: 1200px;
        box-shadow: 0 10px 30px rgba(0,0,0,0.1);
        border-radius: 8px;
        page-break-after: always;
        break-inside: avoid;
    }
    
    .page:last-child {
        page-break-after: auto;
    }
    
    /* Cover page */
    .cover {
        text-align: center;
        display: flex;
        flex-direction: column;
        justify-content: center;
        min-height: 80vh;
    }
    
    .cover h1 {
        font-size: 48px;
        color: #2c3e50;
        margin-bottom: 20px;
        letter-spacing: 2px;
    }
    
    .cover .subtitle {
        font-size: 24px;
        color: #3498db;
        margin-bottom: 40px;
    }
    
    .cover .institution {
        font-size: 20px;
        color: #7f8c8d;
        margin-top: 60px;
        border-top: 2px solid #ecf0f1;
        padding-top: 40px;
    }
    
    .cover .date {
        font-size: 16px;
        color: #95a5a6;
        margin-top: 20px;
    }
    
    /* Table of contents */
    .toc {
        margin: 40px 0;
    }
    
    .toc h2 {
        border-bottom: 2px solid #3498db;
        padding-bottom: 10px;
        margin-bottom: 30px;
    }
    
    .toc ul {
        list-style: none;
        columns: 2;
    }
    
    .toc li {
        margin: 10px 0;
        page-break-inside: avoid;
    }
    
    .toc a {
        text-decoration: none;
        color: #3498db;
    }
    
    .toc a:hover {
        text-decoration: underline;
    }
    
    /* Section headers */
    .section-header {
        background: linear-gradient(135deg, #3498db 0%, #2c3e50 100%);
        color: white;
        padding: 15px 20px;
        border-radius: 8px;
        margin: 30px 0 20px 0;
        page-break-after: avoid;
    }
    
    .section-header h2 {
        margin: 0;
        font-size: 24px;
    }
    
    .section-header p {
        margin: 5px 0 0 0;
        opacity: 0.9;
        font-size: 14px;
    }
    
    /* Timetable tables */
    .timetable {
        width: 100%;
        border-collapse: collapse;
        margin: 20px 0;
        font-size: 12px;
        box-shadow: 0 2px 5px rgba(0,0,0,0.1);
        page-break-inside: avoid;
    }
    
    .timetable th {
        background: #34495e;
        color: white;
        padding: 12px 8px;
        border: 1px solid #2c3e50;
        font-weight: 600;
        text-align: center;
    }
    
    .timetable td {
        border: 1px solid #bdc3c7;
        padding: 8px;
        vertical-align: top;
        background: white;
    }
    
    .time-column {
        background: #ecf0f1;
        font-weight: bold;
        text-align: center;
        width: 70px;
    }
    
    .class-cell {
        font-size: 11px;
        line-height: 1.4;
    }
    
    .course-code {
        font-weight: bold;
        color: #2980b9;
        font-size: 12px;
    }
    
    .class-type {
        color: #e67e22;
        font-size: 10px;
        font-weight: normal;
    }
    
    .teacher-name {
        color: #27ae60;
        font-size: 10px;
    }
    
    .room-name {
        color: #7f8c8d;
        font-size: 10px;
    }
    
    .duration {
        color: #95a5a6;
        font-size: 9px;
    }
    
    /* Compact view for multiple timetables */
    .compact-timetable {
        margin: 15px 0;
        break-inside: avoid;
    }
    
    .compact-timetable h3 {
        background: #ecf0f1;
        padding: 10px;
        margin: 0;
        border-left: 4px solid #3498db;
    }
    
    /* Statistics cards */
    .stats-grid {
        display: grid;
        grid-template-columns: repeat(auto-fit, minmax(250px, 1fr));
        gap: 20px;
        margin: 30px 0;
    }
    
    .stat-card {
        background: #f8f9fa;
        border-radius: 8px;
        padding: 20px;
        text-align: center;
        border-left: 4px solid #3498db;
        page-break-inside: avoid;
    }
    
    .stat-number {
        font-size: 36px;
        font-weight: bold;
        color: #3498db;
    }
    
    .stat-label {
        color: #7f8c8d;
        margin-top: 10px;
    }
    
    /* Room utilization bars */
    .utilization-bar {
        background: #ecf0f1;
        height: 20px;
        border-radius: 10px;
        overflow: hidden;
        margin: 5px 0;
    }
    
    .utilization-fill {
        background: #27ae60;
        height: 100%;
        transition: width 0.3s;
    }
    
    .utilization-fill.low {
        background: #e67e22;
    }
    
    .utilization-fill.critical {
        background: #e74c3c;
    }
    
    /* Index */
    .index-grid {
        display: grid;
        grid-template-columns: repeat(auto-fill, minmax(200px, 1fr));
        gap: 10px;
        margin: 20px 0;
    }
    
    .index-item {
        padding: 5px;
        border-bottom: 1px solid #ecf0f1;
    }
    
    /* Print styles */
    @media print {
        body {
            background: white;
            padding: 0;
            margin: 0;
        }
        
        .page {
            box-shadow: none;
            padding: 20px;
            margin: 0;
            page-break-after: always;
        }
        
        .no-print {
            display: none;
        }
        
        .timetable {
            page-break-inside: avoid;
        }
    }
    
    /* Buttons for interactive PDF (non-print) */
    .no-print {
        text-align: center;
        margin: 20px 0;
    }
    
    .print-button {
        background: #3498db;
        color: white;
        border: none;
        padding: 12px 24px;
        font-size: 16px;
        border-radius: 6px;
        cursor: pointer;
        transition: background 0.3s;
    }
    
    .print-button:hover {
        background: #2980b9;
    }
</style>
"#.to_string()
}

fn build_cover_page(config: &PdfConfig) -> String {
    let now = chrono::Local::now();
    format!(
        r#"<div class="page cover">
    <div>
        <h1>{}</h1>
        <div class="subtitle">{}</div>
        <div class="institution">{}</div>
        <div class="date">Generated on {}</div>
    </div>
</div>"#,
        config.title,
        config.semester,
        config.institution_name,
        now.format("%B %d, %Y")
    )
}

// fn build_table_of_contents() -> String {
//     r#"<div class="page">
//     <div class="toc">
//         <h2>📑 Table of Contents</h2>
//         <ul>
//             <li><a href="#full-timetable ">1. Full Weekly Timetable</a></li>
//             <li><a href="#teacher-timetables ">2. Teacher Timetables</a></li>
//             <li><a href="#program-timetables  ">3. program Timetables</a></li>
//             <li><a href="#room-utilization ">4. Room Utilization Report</a></li>
//             <li><a href="#statistics ">5. Statistics Summary</a></li>
//             <li><a href="#course-index ">6. course Index</a></li>
//         </ul>
//     </div>
// </div>"#.to_string()
// }

fn build_table_of_contents() -> String {
    // Note the double ## at the start and end
    r##"<div class="page">
    <div class="toc">
        <h2>📑 Table of Contents</h2>
        <ul>
            <li><a href="#full-timetable">1. Full Weekly Timetable</a></li>
            <li><a href="#teacher-timetables">2. Teacher Timetables</a></li>
            <li><a href="#program-timetables">3. Program Timetables</a></li>
            <li><a href="#room-utilization">4. Room Utilization Report</a></li>
            <li><a href="#statistics">5. Statistics Summary</a></li>
            <li><a href="#course-index">6. Course Index</a></li>
        </ul>
    </div>
</div>"##.to_string()
}

fn build_full_timetable(
    schedule: &Schedule,
    classes: &[Class],
    courses: &[Course],
    teachers: &[Teacher],
    rooms: &[Room],
    programs: &[Program],
) -> String {
    let mut html = String::new();
    
    html.push_str(r#"<div class="page" id="full-timetable">"#);
    html.push_str(r#"<div class="section-header">"#);
    html.push_str(r#"<h2>📅 Full Weekly Timetable</h2>"#);
    html.push_str(r#"<p>All classes across all departments</p>"#);
    html.push_str(r#"</div>"#);
    
    html.push_str(r#"<table class="timetable">"#);
    html.push_str(r#"<thead><tr>"#);
    html.push_str(r#"<th>Time</th><th>Monday</th><th>Tuesday</th><th>Wednesday</th><th>Thursday</th><th>Friday</th>"#);
    html.push_str(r#"</tr></thead><tbody>"#);
    
    let day_names = ["Monday", "Tuesday", "Wednesday", "Thursday", "Friday"];
    
    // Generate each time slot
    for slot in 0..SLOTS_PER_DAY {
        let time_str = slot_to_time(slot);
        html.push_str(&format!(r#"<tr><td class="time-column">{}</td>"#, time_str));
        
        for day_idx in 0..5 {
            let absolute_slot = day_idx * SLOTS_PER_DAY + slot;
            
            let classes_at_slot: Vec<&ScheduledEntry> = schedule
                .entries
                .iter()
                .filter(|e| e.start_slot == absolute_slot)
                .collect();
            
            if classes_at_slot.is_empty() {
                html.push_str("<td></td>");
            } else {
                html.push_str("<td class=\"class-cell\">");
                for entry in &classes_at_slot {
                    let class = &classes[entry.class_id];
                    let course = &courses[class.course_id];
                    let teacher = &teachers[class.teacher_id];
                    let room = &rooms[entry.room_id];
                    let duration_hours = class.duration_slots as f32 / 2.0;
                    
                    let program_names: Vec<String> = class
                        .program_ids
                        .iter()
                        .map(|&gid| programs[gid].name.clone())
                        .collect();
                    
                    html.push_str(&format!(
                        r#"<div style="margin-bottom: 8px; padding-bottom: 8px; border-bottom: 1px solid #eee;">
                            <div><span class="course-code">{}</span> <span class="class-type">({:?})</span></div>
                            <div class="teacher-name">{}</div>
                            <div class="room-name">{}</div>
                            <div class="duration">{:.1}h</div>
                            <div style="font-size: 8px; color: #95a5a6;">{}</div>
                        </div>"#,
                        course.code,
                        class.class_type,
                        teacher.name,
                        room.name,
                        duration_hours,
                        program_names.join(", ")
                    ));
                }
                html.push_str("</td>");
            }
        }
        html.push_str("</tr>");
    }
    
    html.push_str("</tbody></table>");
    
    // Legend
    html.push_str(r#"<div style="margin-top: 20px; padding: 15px; background: #f8f9fa; border-radius: 8px;">"#);
    html.push_str(r#"<strong>📖 Legend:</strong> <span style="color:#2980b9;">■ course</span> | <span style="color:#e67e22;">■ Type</span> | <span style="color:#27ae60;">■ Teacher</span> | <span style="color:#7f8c8d;">■ Room</span>"#);
    html.push_str(r#"</div>"#);
    html.push_str(r#"</div>"#);
    
    html
}

fn build_teacher_timetables(
    schedule: &Schedule,
    classes: &[Class],
    courses: &[Course],
    teachers: &[Teacher],
    rooms: &[Room],
    programs: &[Program],
) -> String {
    let mut html = String::new();
    
    html.push_str(r#"<div class="page" id="teacher-timetables">"#);
    html.push_str(r#"<div class="section-header">"#);
    html.push_str(r#"<h2>👨‍🏫 Teacher Timetables</h2>"#);
    html.push_str(r#"<p>Individual schedules for each instructor</p>"#);
    html.push_str(r#"</div>"#);
    
    // Show top 10 teachers to avoid too many pages
    let teachers_to_show: Vec<&Teacher> = teachers.iter().take(10).collect();
    
    for teacher in teachers_to_show {
        let teacher_entries: Vec<&ScheduledEntry> = schedule
            .entries
            .iter()
            .filter(|e| classes[e.class_id].teacher_id == teacher.id)
            .collect();
        
        if teacher_entries.is_empty() {
            continue;
        }
        
        html.push_str(&format!(r#"<div class="compact-timetable">"#));
        html.push_str(&format!(r#"<h3>📘 {}</h3>"#, teacher.name));
        
        html.push_str(r#"<table class="timetable" style="font-size: 11px;">"#);
        html.push_str(r#"<thead><tr><th>Day</th><th>Time</th><th>course</th><th>Type</th><th>Room</th><th>programs</th></tr></thead><tbody>"#);
        
        let mut sorted_entries = teacher_entries.clone();
        sorted_entries.sort_by_key(|e| e.start_slot);
        
        for entry in sorted_entries {
            let class = &classes[entry.class_id];
            let course = &courses[class.course_id];
            let room = &rooms[entry.room_id];
            let (day, start_time) = slot_to_day_time(entry.start_slot);
            let end_slot = entry.start_slot + class.duration_slots;
            let (_, end_time) = slot_to_day_time(end_slot);
            
            let program_names: Vec<String> = class
                .program_ids
                .iter()
                .map(|&gid| programs[gid].name.clone())
                .collect();
            
            html.push_str(&format!(
                r#"<tr>
                    <td>{}</td>
                    <td>{}-{}</td>
                    <td><strong>{}</strong></td>
                    <td>{:?}</td>
                    <td>{}</td>
                    <td style="font-size: 9px;">{}</td>
                </tr>"#,
                day,
                start_time,
                end_time,
                course.code,
                class.class_type,
                room.name,
                program_names.join(", ")
            ));
        }
        
        html.push_str("</tbody></table></div>");
        html.push_str("<div style=\"margin-bottom: 30px;\"></div>");
    }
    
    if teachers.len() > 10 {
        html.push_str(&format!(
            r#"<p style="color: #7f8c8d; text-align: center;">Showing 10 of {} teachers. Full list available in data export.</p>"#,
            teachers.len()
        ));
    }
    
    html.push_str(r#"</div>"#);
    html
}

fn build_program_timetables(
    schedule: &Schedule,
    classes: &[Class],
    courses: &[Course],
    teachers: &[Teacher],
    rooms: &[Room],
    programs: &[Program],
) -> String {
    let mut html = String::new();
    
    html.push_str(r#"<div class="page" id="program-timetables">"#);
    html.push_str(r#"<div class="section-header">"#);
    html.push_str(r#"<h2>👥 program Timetables</h2>"#);
    html.push_str(r#"<p>Student program schedules</p>"#);
    html.push_str(r#"</div>"#);
    
    // Show top 10 programs
    let programs_to_show: Vec<&Program> = programs.iter().take(10).collect();
    
    for program in programs_to_show {
        let program_entries: Vec<&ScheduledEntry> = schedule
            .entries
            .iter()
            .filter(|e| classes[e.class_id].program_ids.contains(&program.id))
            .collect();
        
        if program_entries.is_empty() {
            continue;
        }
        
        html.push_str(&format!(r#"<div class="compact-timetable">"#));
        html.push_str(&format!(r#"<h3>🎓 {} ({} students)</h3>"#, program.name, program.size));
        
        html.push_str(r#"<table class="timetable" style="font-size: 11px;">"#);
        html.push_str(r#"<thead><tr><th>Day</th><th>Time</th><th>course</th><th>Type</th><th>Teacher</th><th>Room</th></tr></thead><tbody>"#);
        
        let mut sorted_entries = program_entries.clone();
        sorted_entries.sort_by_key(|e| e.start_slot);
        
        for entry in sorted_entries {
            let class = &classes[entry.class_id];
            let course = &courses[class.course_id];
            let teacher = &teachers[class.teacher_id];
            let room = &rooms[entry.room_id];
            let (day, start_time) = slot_to_day_time(entry.start_slot);
            let end_slot = entry.start_slot + class.duration_slots;
            let (_, end_time) = slot_to_day_time(end_slot);
            
            html.push_str(&format!(
                r#"<tr>
                    <td>{}</td>
                    <td>{}-{}</td>
                    <td><strong>{}</strong></td>
                    <td>{:?}</td>
                    <td>{}</td>
                    <td>{}</td>
                </tr>"#,
                day,
                start_time,
                end_time,
                course.code,
                class.class_type,
                teacher.name,
                room.name
            ));
        }
        
        html.push_str("</tbody></table></div>");
        html.push_str("<div style=\"margin-bottom: 30px;\"></div>");
    }
    
    html.push_str(r#"</div>"#);
    html
}

fn build_room_utilization_report(
    schedule: &Schedule,
    classes: &[Class],
    rooms: &[Room],
    programs: &[Program],
) -> String {
    let mut html = String::new();
    
    html.push_str(r#"<div class="page" id="room-utilization">"#);
    html.push_str(r#"<div class="section-header">"#);
    html.push_str(r#"<h2>🏢 Room Utilization Report</h2>"#);
    html.push_str(r#"<p>Efficiency of space usage across all rooms</p>"#);
    html.push_str(r#"</div>"#);
    
    html.push_str(r#"<table class="timetable">"#);
    html.push_str(r#"<thead><tr><th>Room Name</th><th>Capacity</th><th>Classes</th><th>Avg. Students/Class</th><th>Utilization</th><th>Efficiency</th></tr></thead><tbody>"#);
    
    let mut room_stats: Vec<(usize, u32, u32, u32)> = Vec::new(); // (room_id, classes_count, total_students, capacity)
    
    for room in rooms {
        let room_entries: Vec<&ScheduledEntry> = schedule
            .entries
            .iter()
            .filter(|e| e.room_id == room.id)
            .collect();
        
        if room_entries.is_empty() {
            continue;
        }
        
        let classes_count = room_entries.len() as u32;
        let mut total_students = 0;
        
        for entry in &room_entries {
            let class = &classes[entry.class_id];
            let class_students: u32 = class.program_ids.iter().map(|&gid| programs[gid].size).sum();
            total_students += class_students;
        }
        
        let avg_students = total_students / classes_count;
        let utilization = (avg_students as f64 / room.capacity as f64) * 100.0;
        
        let efficiency_class = if utilization >= 80.0 {
            "excellent"
        } else if utilization >= 60.0 {
            "good"
        } else if utilization >= 40.0 {
            "fair"
        } else {
            "poor"
        };
        
        let bar_color = if utilization >= 80.0 {
            "utilization-fill"
        } else if utilization >= 60.0 {
            "utilization-fill"
        } else {
            "utilization-fill low"
        };
        
        html.push_str(&format!(
            r#"<tr>
                <td><strong>{}</strong></td>
                <td>{}</td>
                <td>{}</td>
                <td>{}</td>
                <td style="min-width: 150px;">
                    <div class="utilization-bar">
                        <div class="{}" style="width: {}%"></div>
                    </div>
                    {:.1}%
                </td>
                <td style="color: {};">{}</td>
            </tr>"#,
            room.name,
            room.capacity,
            classes_count,
            avg_students,
            bar_color,
            utilization,
            utilization,
            if utilization >= 80.0 { "#27ae60" } else if utilization >= 60.0 { "#3498db" } else if utilization >= 40.0 { "#e67e22" } else { "#e74c3c" },
            efficiency_class.to_uppercase()
        ));
        
        room_stats.push((room.id, classes_count, total_students, room.capacity));
    }
    
    html.push_str("</tbody></table>");
    
    // Overall efficiency summary
    let total_capacity: u32 = rooms.iter().map(|r| r.capacity).sum();
    let total_utilized: u32 = room_stats.iter().map(|(_, _, total, _)| *total).sum();
    let overall_utilization = (total_utilized as f64 / (total_capacity as f64 * room_stats.len() as f64)) * 100.0;
    
    html.push_str(&format!(
        r#"<div class="stats-grid" style="margin-top: 30px;">
            <div class="stat-card">
                <div class="stat-number">{:.1}%</div>
                <div class="stat-label">Overall Utilization</div>
            </div>
            <div class="stat-card">
                <div class="stat-number">{}</div>
                <div class="stat-label">Active Rooms</div>
            </div>
            <div class="stat-card">
                <div class="stat-number">{}</div>
                <div class="stat-label">Total Classes</div>
            </div>
        </div>"#,
        overall_utilization,
        room_stats.len(),
        schedule.entries.len()
    ));
    
    html.push_str(r#"</div>"#);
    html
}

fn build_statistics_summary(
    schedule: &Schedule,
    classes: &[Class],
    teachers: &[Teacher],
    rooms: &[Room],
    programs: &[Program],
) -> String {
    let mut html = String::new();
    
    html.push_str(r#"<div class="page" id="statistics">"#);
    html.push_str(r#"<div class="section-header">"#);
    html.push_str(r#"<h2>📊 Statistics Summary</h2>"#);
    html.push_str(r#"<p>Key metrics about the generated timetable</p>"#);
    html.push_str(r#"</div>"#);
    
    // Calculate statistics
    let total_classes = schedule.entries.len();
    let total_teaching_hours: u32 = classes.iter().map(|c| c.duration_slots as u32).sum::<u32>() / 2;
    let total_rooms = rooms.len();
    let total_teachers = teachers.len();
    let total_programs = programs.len();
    
    // Classes per day
    let day_names = ["Monday", "Tuesday", "Wednesday", "Thursday", "Friday"];
    let mut classes_per_day = vec![0; 5];
    for entry in &schedule.entries {
        let day_idx = (entry.start_slot / SLOTS_PER_DAY) as usize;
        if day_idx < 5 {
            classes_per_day[day_idx] += 1;
        }
    }
    
    // Teacher workload distribution
    let mut teacher_loads = vec![0; teachers.len()];
    for entry in &schedule.entries {
        let class = &classes[entry.class_id];
        teacher_loads[class.teacher_id] += 1;
    }
    
    let max_load = teacher_loads.iter().max().unwrap_or(&0);
    let min_load = teacher_loads.iter().filter(|&&x| x > 0).min().unwrap_or(&0);
    let avg_load = teacher_loads.iter().sum::<usize>() as f64 / teachers.iter().filter(|t| teacher_loads[t.id] > 0).count() as f64;
    
    html.push_str(r#"<div class="stats-grid">"#);
    html.push_str(&format!(
        r#"<div class="stat-card"><div class="stat-number">{}</div><div class="stat-label">Total Classes</div></div>"#,
        total_classes
    ));
    html.push_str(&format!(
        r#"<div class="stat-card"><div class="stat-number">{}</div><div class="stat-label">Teaching Hours</div></div>"#,
        total_teaching_hours
    ));
    html.push_str(&format!(
        r#"<div class="stat-card"><div class="stat-number">{}</div><div class="stat-label">Active Rooms</div></div>"#,
        total_rooms
    ));
    html.push_str(&format!(
        r#"<div class="stat-card"><div class="stat-number">{}</div><div class="stat-label">Teachers</div></div>"#,
        total_teachers
    ));
    html.push_str(&format!(
        r#"<div class="stat-card"><div class="stat-number">{}</div><div class="stat-label">Student programs</div></div>"#,
        total_programs
    ));
    html.push_str(r#"</div>"#);
    
    // Daily distribution
    html.push_str(r#"<h3>📆 Daily Class Distribution</h3>"#);
    html.push_str(r#"<table class="timetable" style="width: auto; margin: 0 auto;">"#);
    html.push_str(r#"<thead><tr><th>Day</th><th>Classes</th><th>Visual</th></tr></thead><tbody>"#);
    
    for (day_idx, day_name) in day_names.iter().enumerate() {
        let count = classes_per_day[day_idx];
        let percentage = (count as f64 / total_classes as f64) * 100.0;
        let bar_width = percentage * 2.0; // Scale for visual
        
        html.push_str(&format!(
            r#"<tr>
                <td><strong>{}</strong></td>
                <td>{}</td>
                <td style="min-width: 200px;">
                    <div class="utilization-bar">
                        <div class="utilization-fill" style="width: {}%"></div>
                    </div>
                    {:.1}%
                </td>
            </tr>"#,
            day_name, count, bar_width, percentage
        ));
    }
    html.push_str("</tbody></table>");
    
    // Teacher workload distribution
    html.push_str(r#"<h3>👨‍🏫 Teacher Workload Distribution</h3>"#);
    html.push_str(&format!(
        r#"<p>Average load: {:.1} classes per teacher | Range: {} - {} classes</p>"#,
        avg_load, min_load, max_load
    ));
    
    html.push_str(r#"<div class="stats-grid" style="grid-template-columns: repeat(auto-fit, minmax(150px, 1fr));">"#);
    
    let mut teacher_loads_vec: Vec<(usize, usize)> = teacher_loads
        .iter()
        .enumerate()
        .map(|(id, &load)| (id, load))
        .collect();
    teacher_loads_vec.sort_by(|a, b| b.1.cmp(&a.1));
    
    for (teacher_id, load) in teacher_loads_vec.iter().take(8) {
        if *load > 0 {
            html.push_str(&format!(
                r#"<div class="stat-card" style="text-align: left;">
                    <div class="stat-number" style="font-size: 20px;">{}</div>
                    <div class="stat-label">{}</div>
                </div>"#,
                load,
                teachers[*teacher_id].name.split_whitespace().last().unwrap_or(&teachers[*teacher_id].name)
            ));
        }
    }
    
    html.push_str(r#"</div>"#);
    html.push_str(r#"</div>"#);
    
    html
}

fn build_course_index(courses: &[Course]) -> String {
    let mut html = String::new();
    
    html.push_str(r#"<div class="page" id="course-index">"#);
    html.push_str(r#"<div class="section-header">"#);
    html.push_str(r#"<h2>📚 course Index</h2>"#);
    html.push_str(r#"<p>Complete list of all courses and their codes</p>"#);
    html.push_str(r#"</div>"#);
    
    html.push_str(r#"<div class="index-grid">"#);
    
    for course in courses {
        let teachings: Vec<String> = course.allowed_teachings.iter().map(|t| format!("{:?}", t)).collect();
        html.push_str(&format!(
            r#"<div class="index-item">
                <strong>{}</strong><br>
                <span style="font-size: 11px; color: #7f8c8d;">{}</span><br>
                <span style="font-size: 10px; color: #95a5a6;">{}</span>
            </div>"#,
            course.code,
            course.name,
            teachings.join(", ")
        ));
    }
    
    html.push_str(r#"</div>"#);
    html.push_str(r#"</div>"#);
    
    html
}

fn convert_to_pdf(html_path: &str, pdf_path: &str) -> Result<(), Box<dyn std::error::Error>> {
    // Check if wkhtmltopdf is installed
    let check = Command::new("wkhtmltopdf")
        .arg("--version")
        .output();
    
    if check.is_err() {
        return Err("wkhtmltopdf not found. Install from: https://wkhtmltopdf.org/".into());
    }
    
    // Convert HTML to PDF with good print settings
    let output = Command::new("wkhtmltopdf")
        .args(&[
            "--enable-local-file-access",
            "--margin-top", "15mm",
            "--margin-bottom", "15mm",
            "--margin-left", "10mm",
            "--margin-right", "10mm",
            "--page-size", "A4",
            "--orientation", "Portrait",
            "--encoding", "UTF-8",
            "--print-media-type",
            "--title", "University Timetable",
            html_path,
            pdf_path,
        ])
        .output()?;
    
    if output.status.success() {
        println!("✅ PDF generated: {}", pdf_path);
        println!("   File size: {} KB", std::fs::metadata(pdf_path)?.len() / 1024);
    } else {
        let error = String::from_utf8_lossy(&output.stderr);
        return Err(format!("wkhtmltopdf error: {}", error).into());
    }
    
    Ok(())
}