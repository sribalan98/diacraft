---
id: calendars-gantt-timelines
title: Calendars, Gantt charts and timelines
summary: Build calendars, Gantt charts, PERT task boxes and timelines from the four Schedule stencils, and change their dates in their dialogs.
keywords: calendar, month, week, year, day, appointment, event, gantt, task, milestone, link, indent, outdent, timeline, interval, pert, schedule, dates
site: no
---
Four stencils under **Schedule** build plans on a page: **Calendar Shapes**, **Gantt Chart Shapes**, **PERT Chart Shapes** and **Timeline Shapes**. Open them from **More Shapes**, then **Schedule**. Every date is a day of the calendar: type it as year, month and day, like 2028-02-01.

## Calendars {#calendars}

Drag **Month**, **Week**, **Multiple week**, **Day**, **Thumbnail month** or **Year** onto the page. The calendar is built for today's month, week, day or year, and the **Calendar** dialog opens.

- **Month** and **Thumbnail month**: the month and the year.
- **Week**: the first day. **Multiple week**: the first and the last day, at most 371 days.
- **Day**: the date. **Year**: the year.
- **Weeks begin on**: the day each week row starts with.
- **Shade weekends**: tints Saturdays and Sundays. **Show the title**: the band with the month and year.
- **Language of the names** (thumbnail month and year): the language of the month and weekday names.

Click **OK** to build the calendar again with what you chose: one step that [Cmd+Z](key:Cmd+Z) takes back. **Cancel** keeps the calendar as the drop built it. To change a calendar later, right-click it and choose **Configure...**.

In this dialog and the others of the Schedule stencils, a number box that holds anything but a number keeps the dialog open and says which box it is.

Drop an **Appointment** or a **Multi-day event** on a day of a calendar: it takes that day. Its dialog sets the subject, the place, the date and the times. The 32 small pictures (Clock, Note, Travel-air, Birthday, Sunny and the others) mark a day. **Moon phases** shows the phase you pick on its menu.

## Gantt charts {#gantt}

Drag **Gantt Chart frame** onto the page. A chart of five tasks over two weeks is built, and the **Gantt Chart** dialog opens:

- **Tasks**: how many tasks, up to 200.
- **Timescale starts** and **Timescale ends before**: the days the timescale shows, at most 400 cells in a row.
- **Working days**: the days that are not shaded as days off.
- **Working day starts** and **ends**: the hours of a working day.
- **Lower timescale row** and **Upper timescale row**: days, weeks, months or years.
- **Durations in**: days or weeks.

Each task is a row with its number, its name, start, finish and duration, and a bar over its days. A task with no duration is drawn as a milestone. Right-click a task's bar, row or text to work on it:

- **Link Tasks**: the task starts the day after the task above it finishes, and a line joins them. If a task it already follows finishes later, it starts after that one. Tasks linked after it move later where they need to.
- **Unlink Tasks** takes the task's links away. A copy of a link line is the same link, and the next change to the chart draws one line for it.
- **Indent** makes the task a subtask of the one above, and **Outdent** moves it back. After **Outdent** or **Delete Task**, a task that would be more than one level below the task above it moves up.
- **New Task** adds a task under it, and **Delete Task** deletes it with its row and its links.
- **Scroll To Task** moves the timescale to the task's start. The scale cells also scroll one unit left or right, and to the start or the finish of the tasks.

Each command builds the chart again as one step. To change a task's dates, open its Shape Data, then right-click the frame and choose **Options...** and **OK**: the chart is built again from what its tasks hold.

## Timelines {#timelines}

Drag **Block timeline**, **Line timeline** or **Cylindrical timeline** onto the page. The timeline runs from the first day of this month for six months, and the **Timeline** dialog opens:

- the start and the finish;
- how often the marks are: days, weeks, months, quarters or years, at most 100 marks;
- the day weeks begin on, and the month the fiscal year begins in.

Each mark shows its date. After you move a timeline, open **Configure Timeline...** and click **OK** to bring its marks, milestones and intervals with it.

Drop a milestone or an interval on a timeline: it takes its date from the place it lands. The **Today marker** stands on today's date, and **Elapsed time** runs from the timeline's start to today.

Right-click a timeline, a milestone or an interval to change its form: a block or a line, a diamond or a pin, a bracket or a block.

The **Synchronized milestone**, the **Synchronized interval** and the **Expanded timeline** follow another milestone, interval or timeline. On a page with nothing to follow, DiaCraft does not drop them and says why.

## PERT task boxes {#pert}

**PERT 1** has cells for the early start, the duration, the early finish, the late start, the slack and the late finish around the task's name. **PERT 2** has cells for the scheduled and the actual start and finish. Type the values in the cells. Join the boxes with the connectors of the stencil.

## Limits {#limits}

- A moved milestone keeps its date: configure it again to put it back on its date.
- A task's dates changed in Shape Data move its bar the next time the chart is built.
- Some menu items are shown greyed and cannot be chosen.
