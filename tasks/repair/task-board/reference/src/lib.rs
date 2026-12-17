//! A to-do board that keeps a log of what happened.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Task {
    pub id: u32,
    pub title: String,
    pub tags: Vec<String>,
    pub done: bool,
}

#[derive(Debug, Default)]
pub struct Board {
    tasks: Vec<Task>,
    log: Vec<String>,
    next_id: u32,
}

impl Board {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    #[must_use]
    pub fn tasks(&self) -> &[Task] {
        &self.tasks
    }

    #[must_use]
    pub fn log(&self) -> &[String] {
        &self.log
    }

    fn note(&mut self, line: String) {
        self.log.push(line);
    }

    /// Adds a task and returns its id. Ids start at 1 and are never reused.
    /// Logs `added <id>: <title>`.
    pub fn add(&mut self, title: &str, tags: &[&str]) -> u32 {
        self.next_id += 1;
        let task = Task {
            id: self.next_id,
            title: title.to_owned(),
            tags: tags.iter().map(|t| (*t).to_owned()).collect(),
            done: false,
        };
        let id = task.id;
        self.note(format!("added {id}: {}", task.title));
        self.tasks.push(task);
        id
    }

    /// Marks a task done. Logs `done <id>`. Returns `false` if there is no
    /// such task or it was already done.
    pub fn complete(&mut self, id: u32) -> bool {
        for task in &mut self.tasks {
            if task.id == id && !task.done {
                task.done = true;
                self.log.push(format!("done {id}"));
                return true;
            }
        }
        false
    }

    /// Renames tag `from` to `to` on every task that has it, logging
    /// `retagged <id>` for each. Returns how many tasks changed.
    pub fn retag(&mut self, from: &str, to: &str) -> usize {
        let mut changed = 0;
        for task in &mut self.tasks {
            let mut hit = false;
            for tag in &mut task.tags {
                if tag == from {
                    *tag = to.to_owned();
                    hit = true;
                }
            }
            if hit {
                changed += 1;
                self.log.push(format!("retagged {}", task.id));
            }
        }
        changed
    }

    /// Removes the finished tasks and returns them, both lists keeping their
    /// order.
    pub fn take_done(&mut self) -> Vec<Task> {
        let mut done = Vec::new();
        let mut open = Vec::new();
        for task in std::mem::take(&mut self.tasks) {
            if task.done {
                done.push(task);
            } else {
                open.push(task);
            }
        }
        self.tasks = open;
        done
    }

    /// Every tag in use, sorted, without duplicates.
    #[must_use]
    pub fn all_tags(&self) -> Vec<&str> {
        let mut tags: Vec<&str> = self
            .tasks
            .iter()
            .flat_map(|t| t.tags.iter().map(String::as_str))
            .collect();
        tags.sort_unstable();
        tags.dedup();
        tags
    }
}
