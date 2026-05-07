// pdf.rs — PDF generation using HTML + wkhtmltopdf
use crate::types::{Class, Course, Program, Room, Schedule, ScheduledEntry, Teacher, TimeConfig};
use std::fs::File;
use std::io::Write;
use std::process::Command;

/// Configuration for PDF generation
#[derive(Debug, Clone)]
pub struct PdfConfig {
    pub title: String,
    pub institution_name: String,
    pub academic_year: String,
    pub semester: String,
}

impl Default for PdfConfig {
    fn default() -> Self {
        PdfConfig {
            title: "University Timetable".to_string(),
            institution_name: "University of Technology".to_string(),
            academic_year: "2025-2026".to_string(),
            semester: "Semester 1".to_string(),
        }
    }
}

/// Main function to generate PDF
pub fn generate_timetable_pdf(
    schedule: &Schedule,
    classes: &[Class],
    courses: &[Course],
    teachers: &[Teacher],
    rooms: &[Room],
    programs: &[Program],
    config: &TimeConfig,
    pdf_config: &PdfConfig,
) -> Result<String, Box<dyn std::error::Error>> {
    println!("Generating PDF timetable...");

    let mut html = String::new();

    html.push_str(&build_html_header(pdf_config));
    html.push_str(&build_css_styles());
    html.push_str("<body>");

    // Cover Page
    html.push_str(&build_cover_page(pdf_config));

    // Teacher Timetables
    html.push_str(&build_all_teacher_timetables(
        schedule, classes, courses, teachers, rooms, programs, config,
    ));

    // Program Timetables
    html.push_str(&build_all_program_timetables(
        schedule, classes, courses, teachers, rooms, programs, config,
    ));

    // Room Timetables
    html.push_str(&build_all_room_timetables(
        schedule, classes, courses, teachers, rooms, programs, config,
    ));

    html.push_str("</body></html>");

    // Save HTML
    let html_path = "timetable.html";
    let mut file = File::create(html_path)?;
    file.write_all(html.as_bytes())?;

    println!("HTML generated: {}", html_path);

    // Convert to PDF
    let pdf_path = "timetable.pdf";
    match convert_to_pdf(html_path, pdf_path) {
        Ok(_) => Ok(pdf_path.to_string()),
        Err(e) => {
            eprintln!("PDF conversion failed: {}", e);
            Ok(html_path.to_string())
        }
    }
}

// ==================== HTML & CSS ====================

fn build_html_header(pdf_config: &PdfConfig) -> String {
    format!(
        r#"<!DOCTYPE html>
<html lang="en">
<head>
    <meta charset="UTF-8">
    <title>{} - {}</title>
</head>"#,
        pdf_config.institution_name, pdf_config.title
    )
}

fn build_css_styles() -> String {
    // Stripped out colorful CSS and adapted standard serif style to match the target screenshot
    r#"
<style>
    body {
        font-family: 'Times New Roman', Times, serif;
        background: #ffffff;
        color: #000000;
        margin: 0;
        padding: 20px;
    }
    .page {
        background: white;
        margin: 20px auto;
        padding: 30px;
        max-width: 1400px;
        page-break-after: always;
    }
    .header {
        text-align: center;
        margin-bottom: 30px;
        border-bottom: 2px solid #000000;
        padding-bottom: 20px;
    }
    .header h1 {
        margin: 0;
        font-size: 26px;
    }
    .header .subtitle {
        font-size: 16px;
        margin-top: 8px;
    }

    table {
        width: 100%;
        border-collapse: collapse;
        margin: 25px 0;
        font-size: 11px;
        table-layout: fixed;
    }
    th, td {
        border: 1px solid #000000;
        padding: 6px;
        text-align: left;
        vertical-align: top;
        word-wrap: break-word;
    }
    th {
        font-weight: bold;
        background: #ffffff;
    }
    .day-col {
        width: 80px;
        font-weight: normal;
        vertical-align: middle;
    }
    h2, h3 {
        color: #000000;
        margin: 20px 0 10px 0;
    }
    .class-info {
        margin-bottom: 2px;
        line-height: 1.3;
    }
</style>
"#
    .to_string()
}

fn build_cover_page(pdf_config: &PdfConfig) -> String {
    let now = chrono::Local::now();
    format!(
        r#"<div class="page">
    <div class="header">
        <h1>{}</h1>
        <div class="subtitle">{}</div>
        <p style="margin-top:15px;">Academic Year: {} | {}</p>
        <p style="margin-top:30px; font-size: 14px;">Generated on {}</p>
    </div>
</div>"#,
        pdf_config.title,
        pdf_config.semester,
        pdf_config.academic_year,
        pdf_config.institution_name,
        now.format("%d %B %Y")
    )
}

// ==================== MAIN TIMETABLE BUILDERS ====================

fn build_all_teacher_timetables(
    schedule: &Schedule,
    classes: &[Class],
    courses: &[Course],
    teachers: &[Teacher],
    rooms: &[Room],
    programs: &[Program],
    config: &TimeConfig,
) -> String {
    let mut html = String::new();
    html.push_str(r#"<div class="page"><h2 style="text-align:center;">Teacher Timetables</h2>"#);

    for teacher in teachers {
        let teacher_entries: Vec<&ScheduledEntry> = schedule
            .entries
            .iter()
            .filter(|e| classes[e.class_id].teacher_ids.contains(&teacher.id))
            .collect();

        if teacher_entries.is_empty() {
            continue;
        }

        html.push_str(&format!(
            r#"<h3 style="border-bottom: 1px solid #000; padding-bottom: 5px;">{}</h3>"#,
            teacher.name
        ));

        html.push_str(&build_timetable_table(
            &teacher_entries,
            classes,
            courses,
            teachers,
            rooms,
            programs,
            config,
        ));
    }

    html.push_str("</div>");
    html
}

fn build_all_program_timetables(
    schedule: &Schedule,
    classes: &[Class],
    courses: &[Course],
    teachers: &[Teacher],
    rooms: &[Room],
    programs: &[Program],
    config: &TimeConfig,
) -> String {
    let mut html = String::new();
    html.push_str(r#"<div class="page"><h2 style="text-align:center;">Program Timetables</h2>"#);

    for program in programs {
        let program_entries: Vec<&ScheduledEntry> = schedule
            .entries
            .iter()
            .filter(|e| classes[e.class_id].program_ids.contains(&program.id))
            .collect();

        if program_entries.is_empty() {
            continue;
        }

        html.push_str(&format!(
            r#"<h3 style="border-bottom: 1px solid #000; padding-bottom: 5px;">{} ({} students)</h3>"#,
            program.name, program.size
        ));

        html.push_str(&build_timetable_table(
            &program_entries,
            classes,
            courses,
            teachers,
            rooms,
            programs,
            config,
        ));
    }
    html.push_str("</div>");
    html
}

fn build_all_room_timetables(
    schedule: &Schedule,
    classes: &[Class],
    courses: &[Course],
    teachers: &[Teacher],
    rooms: &[Room],
    programs: &[Program],
    config: &TimeConfig,
) -> String {
    let mut html = String::new();
    html.push_str(r#"<div class="page"><h2 style="text-align:center;">Room Timetables</h2>"#);

    for room in rooms {
        let room_entries: Vec<&ScheduledEntry> = schedule
            .entries
            .iter()
            .filter(|e| e.room_id == room.id)
            .collect();

        if room_entries.is_empty() {
            continue;
        }

        html.push_str(&format!(
            r#"<h3 style="border-bottom: 1px solid #000; padding-bottom: 5px;">{} (Capacity: {} )</h3>"#,
            room.name, room.capacity
        ));

        html.push_str(&build_timetable_table(
            &room_entries,
            classes,
            courses,
            teachers,
            rooms,
            programs,
            config,
        ));
    }
    html.push_str("</div>");
    html
}

fn build_timetable_table(
    entries: &[&ScheduledEntry],
    classes: &[Class],
    courses: &[Course],
    teachers: &[Teacher],
    rooms: &[Room],
    programs: &[Program],
    config: &TimeConfig,
) -> String {
    let mut html = String::new();

    html.push_str(r#"<table>"#);

    // Header Row: Times in columns
    html.push_str(r#"<thead><tr>"#);
    html.push_str(r#"<th class="day-col">Time/Day</th>"#);

    for slot in 0..config.slots_per_day {
        let time_str = config.slot_to_time(slot);
        html.push_str(&format!(r#"<th>{}</th>"#, time_str));
    }
    html.push_str("</tr></thead><tbody>");

    let day_names = ["Monday", "Tuesday", "Wednesday", "Thursday", "Friday"];

    // Iterate Days as Rows
    for (day_idx, day_name) in day_names.iter().enumerate() {
        html.push_str("<tr>");
        html.push_str(&format!(r#"<td class="day-col">{}</td>"#, day_name));

        let mut current_slot = 0;

        while current_slot < config.slots_per_day {
            let absolute_slot = (day_idx as u16) * config.slots_per_day + current_slot as u16;

            // Find if a class STARTS at this exact absolute slot
            if let Some(entry) = entries.iter().find(|e| e.start_slot == absolute_slot) {
                let class = &classes[entry.class_id];
                let duration = class.duration_slots as u32;

                let course = &courses[class.course_id];
                let room = &rooms[entry.room_id];

                let teacher_names: Vec<String> = class
                    .teacher_ids
                    .iter()
                    .filter_map(|&tid| teachers.get(tid).map(|t| t.name.clone()))
                    .collect();

                let teacher_list = if teacher_names.is_empty() {
                    "N/A".to_string()
                } else {
                    teacher_names.join(", ")
                };

                let program_list: Vec<String> = class
                    .program_ids
                    .iter()
                    .filter_map(|&pid| programs.get(pid).map(|p| p.acronym.clone()))
                    .collect();

                let start_time_str = config.slot_to_time(current_slot);
                let end_time_str = config.slot_to_time(current_slot + duration as u16);

                let class_type_str = format!("{:?}", class.class_type);

                // Use colspan to span across multiple time slot columns
                html.push_str(&format!(r#"<td colspan="{}">"#, duration));

                // Formatted content matching the screenshot structure
                html.push_str(&format!(
                    r#"<div class="class-info">{} - {}, {}</div>"#,
                    start_time_str, end_time_str, day_name
                ));
                html.push_str(&format!(
                    r#"<div class="class-info"><em>{} - {}</em>;</div>"#,
                    course.code, class_type_str
                ));
                html.push_str(&format!(
                    r#"<div class="class-info"><strong>Staff:</strong> {};</div>"#,
                    teacher_list
                ));
                html.push_str(&format!(
                    r#"<div class="class-info"><strong>Students:</strong> {};</div>"#,
                    program_list.join(", ")
                ));
                html.push_str(&format!(
                    r#"<div class="class-info"><strong>Venue:</strong> {}</div>"#,
                    room.name
                ));

                html.push_str("</td>");

                // Jump past the slots occupied by this class
                current_slot += duration as u16;
            } else {
                // Check if this slot is covered by a class that started earlier (overlap safety)
                let is_ongoing = entries.iter().any(|e| {
                    let start = e.start_slot;
                    let end = start + classes[e.class_id].duration_slots;
                    start < absolute_slot && absolute_slot < end
                });

                if is_ongoing {
                    // It's covered by an earlier class colspan, skip it without making a <td>
                    current_slot += 1;
                } else {
                    // Truly empty slot
                    html.push_str(r#"<td></td>"#);
                    current_slot += 1;
                }
            }
        }
        html.push_str("</tr>");
    }

    html.push_str("</tbody></table>");
    html
}

fn convert_to_pdf(html_path: &str, pdf_path: &str) -> Result<(), Box<dyn std::error::Error>> {
    let output = Command::new("wkhtmltopdf")
        .args([
            "--margin-top",
            "15mm",
            "--margin-bottom",
            "15mm",
            "--margin-left",
            "10mm",
            "--margin-right",
            "10mm",
            "--page-size",
            "A3",
            "--orientation",
            "Landscape",
            "--enable-local-file-access",
            html_path,
            pdf_path,
        ])
        .output()?;

    if output.status.success() {
        println!("PDF successfully generated: {}", pdf_path);
    } else {
        let err = String::from_utf8_lossy(&output.stderr);
        return Err(format!("wkhtmltopdf failed: {}", err).into());
    }
    Ok(())
}
