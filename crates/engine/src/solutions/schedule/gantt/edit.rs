//! Applying a task action to a chart's model: its tasks, their dates, and the links between them.

use jiff::civil::Date;

use super::super::dates;
use super::{Action, Chart, MAX_TASKS, Task, days_between, default_task};
use crate::draw::Problem;

/// Moves the timescale so that it begins on `start`, keeping its length.
fn scroll(chart: &mut Chart, start: Date) -> Result<(), Problem> {
    let span = days_between(chart.options.start, chart.options.end);
    chart.options.start = start;
    chart.options.end = dates::add_days(start, span).ok_or_else(|| Problem::bad("the timescale runs past the calendar"))?;
    Ok(())
}

/// The task `k`, or a refusal.
fn task_at(chart: &Chart, k: usize) -> Result<&Task, Problem> {
    chart.tasks.get(k).ok_or_else(|| Problem::bad(format!("the chart has no task {}", k + 1)))
}

/// Changes the model as `action` asks for the tasks `tasks` (places from 0, in the order given).
pub fn apply(chart: &mut Chart, action: Action, tasks: &[usize]) -> Result<(), Problem> {
    let first = tasks.first().copied();
    let need = || first.ok_or_else(|| Problem::bad("name a task: a task bar, a row or a text entry of the chart"));
    match action {
        Action::Link => link(chart, tasks)?,
        Action::Unlink => match tasks {
            // One task named (its menu): every link of the task goes.
            [one] => chart.links.retain(|(a, b)| a != one && b != one),
            _ => chart.links.retain(|(a, b)| !(tasks.contains(a) && tasks.contains(b))),
        },
        Action::Outdent => {
            let k = need()?;
            let task = chart.tasks.get_mut(k).ok_or_else(|| Problem::bad("no such task"))?;
            task.level = task.level.saturating_sub(1).max(1);
            hold_levels(chart);
        }
        Action::Indent => indent(chart, need()?)?,
        Action::New => {
            let at = first.map_or(chart.tasks.len(), |k| (k + 1).min(chart.tasks.len()));
            if chart.tasks.len() >= MAX_TASKS {
                return Err(Problem::bad(format!("a Gantt chart holds at most {MAX_TASKS} tasks")));
            }
            let level = first.and_then(|k| chart.tasks.get(k)).map_or(1, |t| t.level);
            let task = Task { level, ..default_task(chart.tasks.len(), chart.options.start) };
            chart.tasks.insert(at, task);
            chart.links = chart.links.iter().map(|(a, b)| (if *a >= at { a + 1 } else { *a }, if *b >= at { b + 1 } else { *b })).collect();
        }
        Action::Delete => {
            let k = need()?;
            task_at(chart, k)?;
            chart.tasks.remove(k);
            chart.links = chart
                .links
                .iter()
                .filter(|(a, b)| *a != k && *b != k)
                .map(|(a, b)| (if *a > k { a - 1 } else { *a }, if *b > k { b - 1 } else { *b }))
                .collect();
            hold_levels(chart);
        }
        Action::ScrollToTask => {
            // From a scale cell, which names no task: the first task.
            let start = task_at(chart, first.unwrap_or(0))?.start;
            scroll(chart, start)?;
        }
        Action::ScrollToStart => {
            let start = chart.tasks.iter().map(|t| t.start).min().unwrap_or(chart.options.start);
            scroll(chart, start)?;
        }
        Action::ScrollToFinish => {
            let span = days_between(chart.options.start, chart.options.end);
            let finish = chart.tasks.iter().map(|t| t.finish).max().unwrap_or(chart.options.end);
            let start = dates::add_days(finish, 1 - span).ok_or_else(|| Problem::bad("the timescale runs past the calendar"))?;
            scroll(chart, start)?;
        }
        Action::ScrollLeft | Action::ScrollRight => {
            let unit = chart.options.primary;
            let start = if action == Action::ScrollRight {
                unit.next(unit.start_of(chart.options.start))
            } else {
                unit.start_of(chart.options.start).checked_sub(jiff::Span::new().days(1)).ok().map(|d| unit.start_of(d))
            };
            scroll(chart, start.ok_or_else(|| Problem::bad("the timescale runs past the calendar"))?)?;
        }
    }
    Ok(())
}

/// Moves `task` so that it starts the day after `finish`, keeping its length.
fn start_after(task: &mut Task, finish: Date) -> Result<(), Problem> {
    let length = days_between(task.start, task.finish);
    task.start = dates::add_days(finish, 1).ok_or_else(|| Problem::bad("the task runs past the calendar"))?;
    task.finish = dates::add_days(task.start, length).ok_or_else(|| Problem::bad("the task runs past the calendar"))?;
    Ok(())
}

/// Places `root`, just linked to, the day after the latest of the tasks it follows ends, then moves the tasks that follow it (finish to start, along the chart's links) where they
/// would start before a task they follow ends, as far as the links go. `held` is the task `root` has just been linked from: it is not moved, nor is anything beyond it
/// by way of it. A link back to a task already on the path is not followed, so a ring of links ends. At most [`MAX_TASKS`] tasks, each placed once.
fn push_followers(chart: &mut Chart, root: usize, held: usize) -> Result<(), Problem> {
    // The links by task, made once: what comes after each task and what each follows. A link that names no task of the chart is left out.
    let mut after: Vec<Vec<usize>> = vec![Vec::new(); chart.tasks.len()];
    let mut before: Vec<Vec<usize>> = vec![Vec::new(); chart.tasks.len()];
    for &(from, to) in &chart.links {
        if from < chart.tasks.len() && to < chart.tasks.len() {
            if let Some(list) = after.get_mut(from) {
                list.push(to);
            }
            if let Some(list) = before.get_mut(to) {
                list.push(from);
            }
        }
    }
    // The tasks after `root` in an order in which each comes after the ones it follows (a walk of the links, depth first, each task listed once all after it are).
    let mut seen = vec![false; chart.tasks.len()];
    if let Some(held) = seen.get_mut(held) {
        *held = true;
    }
    let mut order = Vec::new();
    let mut stack = vec![(root, false)];
    while let Some((task, done)) = stack.pop() {
        if done {
            order.push(task);
            continue;
        }
        match seen.get_mut(task) {
            Some(seen) if !*seen => *seen = true,
            _ => continue,
        }
        stack.push((task, true));
        let next = after.get(task).into_iter().flatten().filter(|to| !seen.get(**to).copied().unwrap_or(true));
        stack.extend(next.map(|to| (*to, false)));
    }
    // The tasks of the walk wait to be placed; every other task stands where it is.
    let mut waiting = vec![false; chart.tasks.len()];
    for task in &order {
        if let Some(waiting) = waiting.get_mut(*task) {
            *waiting = true;
        }
    }
    for &task in order.iter().rev() {
        let latest = before
            .get(task)
            .into_iter()
            .flatten()
            .filter(|from| !waiting.get(**from).copied().unwrap_or(false))
            .filter_map(|from| chart.tasks.get(*from).map(|t| t.finish))
            .max();
        // The task linked to starts just after, so it comes back as well as goes on; a task that follows it moves only on.
        if let Some(finish) = latest
            && let Some(follower) = chart.tasks.get_mut(task)
            && (task == root || follower.start <= finish)
        {
            start_after(follower, finish)?;
        }
        if let Some(waiting) = waiting.get_mut(task) {
            *waiting = false;
        }
    }
    Ok(())
}

/// Links each task named to the next one named, finish to start.
fn link(chart: &mut Chart, tasks: &[usize]) -> Result<(), Problem> {
    if tasks.len() < 2 {
        return Err(Problem::bad("link at least two tasks"));
    }
    for pair in tasks.windows(2) {
        let [a, b] = [pair.first().copied().unwrap_or(0), pair.get(1).copied().unwrap_or(0)];
        if a == b {
            continue;
        }
        task_at(chart, a)?;
        task_at(chart, b)?;
        if !chart.links.contains(&(a, b)) {
            chart.links.push((a, b));
        }
        push_followers(chart, b, a)?;
    }
    Ok(())
}

/// Lifts each task that stands more than one outline level below the task above it, after one has left or risen: the first task is at level 1.
fn hold_levels(chart: &mut Chart) {
    let mut most = 1;
    for task in &mut chart.tasks {
        task.level = task.level.min(most);
        most = task.level.saturating_add(1);
    }
}

/// Indents the task `k`: one level below the task above at the most.
fn indent(chart: &mut Chart, k: usize) -> Result<(), Problem> {
    let above = k
        .checked_sub(1)
        .and_then(|j| chart.tasks.get(j))
        .map(|t| t.level)
        .ok_or_else(|| Problem::bad("the first task cannot be indented: no task is above it"))?;
    let task = chart.tasks.get_mut(k).ok_or_else(|| Problem::bad("no such task"))?;
    if task.level > above {
        return Err(Problem::bad(format!("task {} is already one level below the task above", k + 1)));
    }
    task.level += 1;
    Ok(())
}
