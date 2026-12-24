use std::collections::BTreeMap;
pub type Skills=BTreeMap<String,Skill>;
pub struct Skill { pub meta: Metadata }
pub struct Metadata {pub requires:Vec<String>}
pub fn closure<'a>(
    skills: &Skills,
    roots: impl IntoIterator<Item = &'a String>,
) -> Result<Vec<String>, String> {
    fn visit(
        skills: &Skills,
        name: &str,
        stack: &mut Vec<String>,
        done: &mut Vec<String>,
    ) -> Result<(), String> {
        if done.iter().any(|known| known == name) {
            return Ok(());
        }
        let repeated = stack.iter().any(|open| open == name);
        stack.push(name.to_owned());
        if repeated {
            return Err(format!("cycle: {}", stack.join(" -> ")));
        }
        let skill = skills
            .get(name)
            .ok_or_else(|| format!("unknown skill: {name}"))?;
        for dependency in &skill.meta.requires {
            visit(skills, dependency, stack, done)?;
        }
        stack.pop();
        done.push(name.to_owned());
        Ok(())
    }

    let mut done = Vec::new();
    for name in roots {
        visit(skills, name, &mut Vec::new(), &mut done)?;
    }
    Ok(done)
}
