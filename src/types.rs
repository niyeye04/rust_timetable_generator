// types.rs — All core data structures for the timetable generator

use serde::{Deserialize, Serialize};

// ─────────────────────────────────────────────
//  TIME REPRESENTATION
//  We use 30-minute slots. Slot 0 = 8:00 AM.
//  slot_to_time(0)  -> "08:00"
//  slot_to_time(1)  -> "08:30"
//  slot_to_time(3)  -> "09:30"  ← yes, minutes work!
//
//  Per day: 8:00 AM to 9:00 PM = 26 slots
//  Full week: 5 days × 26 slots = 130 slots
// ─────────────────────────────────────────────

pub const SLOTS_PER_DAY: u16 = 26; // 8:00 AM – 9:00 PM in 30-min blocks
pub const DAYS: u8 = 5;            // Monday–Friday
pub const TOTAL_SLOTS: u16 = SLOTS_PER_DAY * DAYS as u16; // 130

/// Convert a slot index to a human-readable time string.
/// slot 0 → "08:00", slot 1 → "08:30", slot 3 → "09:30"
pub fn slot_to_time(slot: u16) -> String {
    let minutes_from_8am = slot * 30;
    let hour = 8 + minutes_from_8am / 60;
    let minute = minutes_from_8am % 60;
    format!("{:02}:{:02}", hour, minute)
}

/// Convert a slot index to (day_name, time_string)
pub fn slot_to_day_time(slot: u16) -> (String, String) {
    let day_index = slot / SLOTS_PER_DAY;
    let time_slot = slot % SLOTS_PER_DAY;
    let day = match day_index {
        0 => "Monday",
        1 => "Tuesday",
        2 => "Wednesday",
        3 => "Thursday",
        4 => "Friday",
        _ => "Unknown",
    };
    (day.to_string(), slot_to_time(time_slot))
}

// ─────────────────────────────────────────────
//  CORE ENTITIES
// ─────────────────────────────────────────────

/// A teacher/lecturer
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Teacher {
    pub id: usize,
    pub name: String,
}

/// A physical room (classroom, lab, lecture hall)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Room {
    pub id: usize,
    pub name: String,
    pub capacity: u32,
    pub room_type: RoomType,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum RoomType {
    Lecture,
    Lab,
    Tutorial,
}

/// A student program (e.g. "CS Year 2 program A")
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Program {
    pub id: usize,
    pub name: String,
    pub size: u32,
}

/// A class that needs to be scheduled.
/// This is the thing the algorithm places into the timetable.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Class {
    pub id: usize,
    pub course_id: usize,
    pub class_type: ClassType,
    pub teacher_id: usize,
    pub program_ids: Vec<usize>,       // which student programs attend this
    pub allowed_room_ids: Vec<usize>, // which rooms this can be held in
    pub duration_slots: u16,          // how many 30-min slots it lasts (2 = 1 hour)
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Course {
    pub id: usize,
    pub(crate) name: String,
    pub(crate) code: String,
    pub(crate) allowed_teachings: Vec<TeachingType>
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum TeachingType {
    Lecture,
    Tutorial,
    Lab,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum ClassType {
    Lecture,
    Tutorial,
    Lab,
}

// ─────────────────────────────────────────────
//  SCHEDULED ENTRY
//  A Class that has been assigned a time + room.
// ─────────────────────────────────────────────

/// One placed class in the final timetable.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScheduledEntry {
    pub class_id: usize,
    pub room_id: usize,
    /// Absolute slot (0–129). Use slot_to_day_time() to convert.
    pub start_slot: u16,
}

impl ScheduledEntry {
    /// Returns all absolute slots this entry occupies.
    /// A 2-slot class starting at slot 5 occupies [5, 6].
    pub fn occupied_slots(&self, classes: &[Class]) -> Vec<u16> {
        let duration = classes[self.class_id].duration_slots;
        (self.start_slot..self.start_slot + duration).collect()
    }

    /// Human-readable day + start time
    pub fn display_time(&self) -> (String, String) {
        slot_to_day_time(self.start_slot)
    }
}

// ─────────────────────────────────────────────
//  THE SCHEDULE
//  Just a Vec of placed entries.
//  We query it with helper methods rather than
//  a fixed matrix — flexible and sparse.
// ─────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Schedule {
    pub entries: Vec<ScheduledEntry>,
}

impl Schedule {
    pub fn new() -> Self {
        Schedule { entries: Vec::new() }
    }

    /// All entries for a specific teacher
    pub fn for_teacher<'a>(&'a self, teacher_id: usize, classes: &'a [Class]) -> Vec<&'a ScheduledEntry> {
        self.entries
            .iter()
            .filter(|e| classes[e.class_id].teacher_id == teacher_id)
            .collect()
    }

    /// All entries for a specific student program
    pub fn for_program<'a>(&'a self, program_id: usize, classes: &'a [Class]) -> Vec<&'a ScheduledEntry> {
        self.entries
            .iter()
            .filter(|e| classes[e.class_id].program_ids.contains(&program_id))
            .collect()
    }

    /// All entries in a specific room
    pub fn for_room(&self, room_id: usize) -> Vec<&ScheduledEntry> {
        self.entries.iter().filter(|e| e.room_id == room_id).collect()
    }
}
