use std::collections::BTreeMap;

pub type Skills = BTreeMap<String, Skill>;

pub struct Skill {
    pub meta: Metadata,
}

pub struct Metadata {
    pub requires: Vec<String>,
}

pub fn closure<'a>(
    skills: &Skills,
    roots: impl IntoIterator<Item = &'a String>,
) -> Result<Vec<String>, String> {
    enum State {
        Visiting,
        Done,
    }

    struct Frame<'s> {
        name: &'s str,
        dependencies: std::slice::Iter<'s, String>,
    }

    // Recursive calls could overflow on deep chains, and linear scans of the
    // active path and completed list could make traversal quadratic.
    //
    // With N workspace targets, R reached targets, E examined edges, and K
    // examined root entries, traversal takes O((R + E + K) log(N + 2)) key
    // comparisons, plus output construction. The state map and one cursor per
    // active target use O(R) auxiliary space even when dependency lists are dense.
    let mut states: BTreeMap<&str, State> = BTreeMap::new();
    let mut stack: Vec<Frame<'_>> = Vec::new();
    let mut done = Vec::new();
    let mut roots = roots.into_iter();

    loop {
        let name = if let Some(frame) = stack.last_mut() {
            match frame.dependencies.next() {
                Some(dependency) => dependency.as_str(),
                None => {
                    let name = frame.name;
                    stack.pop();
                    states.insert(name, State::Done);
                    done.push(name.to_owned());
                    continue;
                }
            }
        } else {
            let Some(root) = roots.next() else {
                return Ok(done);
            };
            root.as_str()
        };

        // Examine one edge at a time and exhaust each root before taking the
        // next. Checking state before lookup preserves the first DFS failure.
        match states.get(name) {
            Some(State::Done) => continue,
            Some(State::Visiting) => {
                // Include the whole path from this root and the repeated name.
                let mut error = String::from("cycle: ");
                for frame in &stack {
                    error.push_str(frame.name);
                    error.push_str(" -> ");
                }
                error.push_str(name);
                return Err(error);
            }
            None => {}
        }

        let (key, skill) = skills
            .get_key_value(name)
            .ok_or_else(|| format!("unknown skill: {name}"))?;
        let name = key.as_str();
        states.insert(name, State::Visiting);
        stack.push(Frame {
            name,
            dependencies: skill.meta.requires.iter(),
        });
    }
}
