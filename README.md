# University Timetable Generator

A high-performance Rust application designed to generate optimized, conflict-free university timetables and export them into clean, structured PDF and HTML documents.

## Overview

I've always wondered how my University is able to generate class timetables for all of its courses and collages given that there are alot of them, and the scheduling process is so complex(I think). so I decided to build this tool to help me understand and optimize the scheduling process.
The University Timetable Generator addresses the complex university scheduling problem using a multi-phase optimization algorithm. It processes input datasets—including teachers, courses, classes, student programs, room capacities, and time configurations—to produce schedules optimized for conflict avoidance, minimal idle time, and effective room utilization.

The application automatically builds organized HTML reports.
## Key Features

* **Categorized Views**: Automatically builds distinct timetable views for Teachers, Student Programs, and Rooms/Venues.
* **Conflict-Free Scheduling**: Eliminates overlapping assignments for instructors, student cohorts, and venues.
* **Automated PDF Export**: Renders HTML templates and converts them to print-ready landscape PDFs using `wkhtmltopdf`.


## How It Works

The generation process relies on two core modules: Constraint Evaluation and the Scheduling Engine.

### 1. Constraint Architecture

The system evaluates schedule quality using two distinct levels of rules:

* **Hard Constraints (Mandatory)**
  * **Teacher Conflicts**: Prevents an instructor from being assigned to multiple places at once.
  * **Room Conflicts**: Ensures a venue holds no more than one class simultaneously.
  * **Program Conflicts**: Prevents overlapping class schedules for any student cohort.
  * and others ...
  
* **Soft Constraints (Optimization Preferences)**
  * **Student Idle Gaps**: Penalizes large gaps between classes for student groups on the same day.
  * **Room Utilization**: Penalizes assigning small student groups to oversized halls to optimize space usage.
  * and others ...

### 2. Scheduler Engine

The engine constructs the timetable using a two-phase optimization process:

* **Phase 1: Hard Constraint Resolution**
  * Generates an initial random assignment.
  * Applies local search mutations (time shifts, room swaps, day changes) paired with a targeted repair mechanism.
  * Iterates rapidly until all hard constraint violations are completely eliminated.

* **Phase 2: Simulated Annealing (Soft Cost Optimization)**
  * Begins with the valid schedule from Phase 1 and strictly rejects any moves that reintroduce hard conflicts.
  * Uses a controlled cooling temperature schedule to evaluate soft cost trade-offs.
  * Systematically accepts occasional non-improving states early in the run to escape local minima, gradually settling into a high-quality global optimum as the temperature approaches zero.

## Future Implementations

* **The initial plan of this was to be put in a backend system(just like how my university does it) where the data including courses, teachers, and rooms can be queried from the database and the timetable can be generated dynamically, so this would be implemended in the future**
* **Make the generation Faster**: At the moment, the generation process is relatively slow, future optimization is needed.
