// types.rs — All core data structures for the timetable generator

use serde::{Deserialize, Serialize};

// TODO: Error handling to this if one put values that can't work
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TimeConfig {
    pub start_hour: u8,
    pub start_minute: u8,
    pub minutes_per_slot: u16,
    pub slots_per_day: u16,
    pub days: u8,
}

impl Default for TimeConfig {
    fn default() -> Self {
        Self {
            start_hour: 7,
            start_minute: 30,
            minutes_per_slot: 30,
            slots_per_day: 26,
            days: 5, //5 (Mon-Fri)
        }
    }
}

impl TimeConfig {
    pub fn slot_to_time(&self, slot: u16) -> String {
        let total_minutes =
            (self.start_hour as u16 * 60 + self.start_minute as u16) + slot * self.minutes_per_slot;

        let hour = total_minutes / 60;
        let minute = total_minutes % 60;
        format!("{:02}:{:02}", hour, minute)
    }

    pub fn slot_to_day_time(&self, slot: u16) -> (String, String) {
        let day_index = slot / self.slots_per_day;
        let time_slot = slot % self.slots_per_day;

        // TODO: Handle error here if number is greter than 6
        let day = match day_index {
            0 => "Monday",
            1 => "Tuesday",
            2 => "Wednesday",
            3 => "Thursday",
            4 => "Friday",
            5 => "Saturday",
            6 => "Sunday",
            _ => "Nothing",
        };
        (day.to_string(), self.slot_to_time(time_slot))
    }

    // Helper
    pub fn total_slots(&self) -> u16 {
        self.slots_per_day * self.days as u16
    }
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

/// A student program (e.g. "Computer Science Year 2, CS Year 1")
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Program {
    pub id: usize,
    pub name: String,
    pub size: u32,
    pub acronym: String, // CS for Computer Science
}

/// A class that needs to be scheduled.
/// This is the thing the algorithm places into the timetable.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Class {
    pub id: usize,
    pub course_id: usize,
    pub class_type: ClassType,
    pub teacher_ids: Vec<usize>, // Teacher(s) who will teach the class
    pub program_ids: Vec<usize>, // which student programs attend this
    pub allowed_room_ids: Vec<usize>, // which rooms this can be held in
    pub duration_slots: u16,     // how many 30-min slots it lasts (2 = 1 hour)
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Course {
    pub id: usize,
    pub(crate) name: String,
    pub(crate) code: String,
    pub(crate) allowed_teachings: Vec<TeachingType>,
    pub(crate) teacher_ids: Vec<usize>, // which teachers teach this course
    pub(crate) program_ids: Vec<usize>, // Which programs study this course
}

/// This represents the type of teaching (lecture, tutorial, lab) and the number of required sessions for rach teaching.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum TeachingType {
    Lecture { required_sessions: u16 },
    Tutorial { required_sessions: u16 },
    Lab { required_sessions: u16 },
}

impl TeachingType {
    pub fn required_sessions(&self) -> u16 {
        match self {
            TeachingType::Lecture { required_sessions } => *required_sessions,
            TeachingType::Tutorial { required_sessions } => *required_sessions,
            TeachingType::Lab { required_sessions } => *required_sessions,
        }
    }

    pub fn to_class_type(&self) -> ClassType {
        match self {
            TeachingType::Lecture { .. } => ClassType::Lecture,
            TeachingType::Tutorial { .. } => ClassType::Tutorial,
            TeachingType::Lab { .. } => ClassType::Lab,
        }
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize,Eq, Hash, PartialEq)]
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
        let duration = classes
            .get(self.class_id)
            .map(|c| c.duration_slots)
            .unwrap_or(1);
        let end_slot = self.start_slot + duration;

        (self.start_slot..end_slot).collect()
    }

    // /// Human-readable day + start time
    // pub fn display_time(&self) -> (String, String) {
    //     slot_to_day_time(self.start_slot)
    // }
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
        Schedule {
            entries: Vec::new(),
        }
    }

    /// All entries for a specific teacher
    pub fn for_teacher<'a>(
        &'a self,
        teacher_id: usize,
        classes: &'a [Class],
    ) -> Vec<&'a ScheduledEntry> {
        self.entries
            .iter()
            .filter(|e| {
                classes
                    .get(e.class_id)
                    .map_or(false, |c| c.teacher_ids.contains(&teacher_id))
            })
            .collect()
    }

    /// All entries for a specific student program
    pub fn for_program<'a>(
        &'a self,
        program_id: usize,
        classes: &'a [Class],
    ) -> Vec<&'a ScheduledEntry> {
        self.entries
            .iter()
            .filter(|e| {
                classes
                    .get(e.class_id)
                    .map_or(false, |c| c.program_ids.contains(&program_id))
            })
            .collect()
    }
    /// All entries in a specific room
    pub fn for_room(&self, room_id: usize) -> Vec<&ScheduledEntry> {
        self.entries
            .iter()
            .filter(|e| e.room_id == room_id)
            .collect()
    }
}
