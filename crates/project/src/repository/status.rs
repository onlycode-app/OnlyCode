use super::{Change, Repository, Status};

const FIELDS_BEFORE_PATH: usize = 8;
const FIELDS_BEFORE_CONFLICT_PATH: usize = 10;

impl Repository {
    pub(super) fn fill(&mut self, output: &str) {
        for line in output.split('\0') {
            match line.split_once(' ') {
                Some(("#", header)) => self.read_header(header),
                Some(("1", change)) => self.read_change(change),
                Some(("u", conflict)) => self.read_conflict(conflict),
                Some(("?", path)) => {
                    let change = self.change(path, Status::Untracked);
                    self.unstaged.push(change);
                }
                _ => {}
            }
        }
        self.unstaged.sort_by(|a, b| a.path.cmp(&b.path));
        self.staged.sort_by(|a, b| a.path.cmp(&b.path));
    }

    fn read_header(&mut self, header: &str) {
        match header.split_once(' ') {
            Some(("branch.oid", id)) if id != "(initial)" => self.head = Some(id.to_owned()),
            Some(("branch.head", name)) if name != "(detached)" => {
                self.branch = Some(name.to_owned());
            }
            Some(("branch.upstream", name)) => self.upstream = Some(name.to_owned()),
            Some(("branch.ab", counts)) => (self.ahead, self.behind) = read_counts(counts),
            _ => {}
        }
    }

    fn read_change(&mut self, change: &str) {
        let Some(path) = change.splitn(FIELDS_BEFORE_PATH, ' ').last() else {
            return;
        };
        let mut codes = change.chars();
        if let Some(status) = codes.next().and_then(read_status) {
            let change = self.change(path, status);
            self.staged.push(change);
        }
        if let Some(status) = codes.next().and_then(read_status) {
            let change = self.change(path, status);
            self.unstaged.push(change);
        }
    }

    fn read_conflict(&mut self, conflict: &str) {
        if let Some(path) = conflict.splitn(FIELDS_BEFORE_CONFLICT_PATH, ' ').last() {
            let change = self.change(path, Status::Conflicted);
            self.conflicts.push(change);
        }
    }

    fn change(&self, path: &str, status: Status) -> Change {
        Change {
            path: self.root.join(path),
            status,
        }
    }
}

fn read_status(code: char) -> Option<Status> {
    match code {
        '.' => None,
        'A' => Some(Status::Added),
        'D' => Some(Status::Deleted),
        _ => Some(Status::Modified),
    }
}

fn read_counts(counts: &str) -> (usize, usize) {
    let mut counts = counts
        .split(' ')
        .map(|count| count[1..].parse().unwrap_or(0));
    (counts.next().unwrap_or(0), counts.next().unwrap_or(0))
}
