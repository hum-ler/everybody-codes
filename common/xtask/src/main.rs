use std::{env, fs};

use anyhow::{Context, Result, bail};

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
struct SolutionInfo {
    event_or_story: u16,
    quest: u8,
    has_part_1: bool,
    has_part_2: bool,
    has_part_3: bool,
}

fn main() -> Result<()> {
    let args: Vec<String> = env::args().collect();

    match args.len() {
        1 => sync_solutions()?,
        3 => {
            let event_or_story: u16 = args[1].parse().context("Invalid event or story format")?;
            let quest: u8 = args[2].parse().context("Invalid quest format")?;
            if !((1..=4).contains(&event_or_story) || (2024..=2026).contains(&event_or_story)) {
                bail!("Event must be between 2024 and 2026 and Story must be between 1 and 4");
            }
            if !(1..=20).contains(&quest) {
                bail!("Quest must be between 1 and 20");
            }
            init_solution(event_or_story, quest)?;
            sync_solutions()?;
        }
        _ => bail!("Usage:\n  cargo xtask\n  cargo xtask <EVENT_OR_STORY> <QUEST>"),
    }

    Ok(())
}

fn find_workspace_root() -> Result<std::path::PathBuf> {
    let mut dir = env::current_dir()?;
    loop {
        if dir.join("Cargo.toml").exists() {
            let content = fs::read_to_string(dir.join("Cargo.toml"))?;
            if content.contains("[workspace]") {
                return Ok(dir);
            }
        }
        if !dir.pop() {
            break;
        }
    }
    bail!("Could not find workspace root containing Cargo.toml with [workspace]")
}

fn register_workspace_member(root: &std::path::Path, event: u16) -> Result<()> {
    let cargo_toml_path = root.join("Cargo.toml");
    let content = fs::read_to_string(&cargo_toml_path)?;
    let member_str = format!("    \"{}/*\",", event);

    if content.contains(&format!("\"{}/*\"", event)) {
        return Ok(()); // Already registered
    }

    let mut lines: Vec<String> = content.lines().map(|s| s.to_string()).collect();
    let mut insert_index = None;
    let mut in_members = false;

    for (i, line) in lines.iter().enumerate() {
        if line.trim().starts_with("members = [") {
            in_members = true;
            continue;
        }
        if in_members && line.trim().starts_with(']') {
            insert_index = Some(i);
            break;
        }
    }

    if let Some(idx) = insert_index {
        lines.insert(idx, member_str);
        fs::write(&cargo_toml_path, lines.join("\n") + "\n")?;
        println!("Registered \"{}/*\" in workspace root Cargo.toml", event);
    } else {
        bail!("Could not find workspace members list in root Cargo.toml");
    }

    Ok(())
}

fn init_solution(event_or_story: u16, quest: u8) -> Result<()> {
    let root = find_workspace_root()?;
    let crate_dir = root
        .join(event_or_story.to_string())
        .join(quest.to_string());

    if crate_dir.exists() {
        bail!("Solution directory already exists: {:?}", crate_dir);
    }

    let src_dir = crate_dir.join("src");
    fs::create_dir_all(&src_dir)?;

    // Write day src/lib.rs solution template.
    let template = r#"use std::fmt::Display;

use anyhow::Result;

pub fn part_1(notes: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_1(notes)?))
}

pub fn part_2(notes: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_2(notes)?))
}

pub fn part_3(notes: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_3(notes)?))
}

mod solution {
    use anyhow::Result;

    pub(super) fn part_1(notes: &str) -> Result<i32> {
        todo!()
    }

    pub(super) fn part_2(notes: &str) -> Result<i32> {
        todo!()
    }

    pub(super) fn part_3(notes: &str) -> Result<i32> {
        todo!()
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn example_1() -> Result<()> {
            let notes = "PLACEHOLDER";

            assert_eq!(part_1(notes)?, 0);

            Ok(())
        }

        #[test]
        fn example_2() -> Result<()> {
            let notes = "PLACEHOLDER";

            assert_eq!(part_2(notes)?, 0);

            Ok(())
        }

        #[test]
        fn example_3() -> Result<()> {
            let notes = "PLACEHOLDER";

            assert_eq!(part_3(notes)?, 0);

            Ok(())
        }
    }
}
"#;
    fs::write(src_dir.join("lib.rs"), template)?;

    // Write day Cargo.toml.
    let cargo_toml = format!(
        r#"[package]
name = "ec-{}-{}"
version = "0.1.0"
edition = "2024"

[dependencies]
anyhow.workspace = true
"#,
        event_or_story, quest
    );
    fs::write(crate_dir.join("Cargo.toml"), cargo_toml)?;

    // Register the event in workspace members.
    register_workspace_member(&root, event_or_story)?;

    println!(
        "Initialised solution for Event or Story {}, Quest {}",
        event_or_story, quest
    );
    Ok(())
}

fn sync_solutions() -> Result<()> {
    let root = find_workspace_root()?;
    let mut solutions = Vec::new();

    for entry in fs::read_dir(&root)? {
        let entry = entry?;
        let path = entry.path();
        if !path.is_dir() {
            continue;
        }
        let event_or_story_name = entry.file_name();
        let event_or_story_str = event_or_story_name.to_string_lossy();
        let Ok(event_or_story) = event_or_story_str.parse::<u16>() else {
            continue;
        };

        for sub_entry in fs::read_dir(&path)? {
            let sub_entry = sub_entry?;
            let sub_path = sub_entry.path();
            if !sub_path.is_dir() {
                continue;
            }
            let quest_name = sub_entry.file_name();
            let quest_str = quest_name.to_string_lossy();
            let Ok(quest) = quest_str.parse::<u8>() else {
                continue;
            };

            let lib_path = sub_path.join("src/lib.rs");
            if sub_path.join("Cargo.toml").exists() && lib_path.exists() {
                let lib_content = fs::read_to_string(&lib_path)?;
                let has_part_1 = lib_content.contains("pub fn part_1");
                let has_part_2 = lib_content.contains("pub fn part_2");
                let has_part_3 = lib_content.contains("pub fn part_3");
                solutions.push(SolutionInfo {
                    event_or_story,
                    quest,
                    has_part_1,
                    has_part_2,
                    has_part_3,
                });
            }
        }
    }

    solutions.sort();

    // 1. Write common/router/Cargo.toml.
    let mut deps = String::new();
    for sol in &solutions {
        deps.push_str(&format!(
            "ec-{}-{}.path = \"../../{}/{}\"\n",
            sol.event_or_story, sol.quest, sol.event_or_story, sol.quest
        ));
    }

    let cargo_toml_content = format!(
        r#"# This file is automatically generated by cargo xtask. Do not edit manually.

[package]
name = "ec-common-router"
version = "0.1.0"
edition = "2024"

[dependencies]
anyhow.workspace = true
{}"#,
        deps
    );

    let router_dir = root.join("common/router");
    fs::create_dir_all(&router_dir)?;
    fs::write(router_dir.join("Cargo.toml"), cargo_toml_content)?;

    // 2. Write common/router/src/lib.rs.
    let mut match_arms = String::new();
    for sol in &solutions {
        let crate_ident = format!("ec_{}_{}", sol.event_or_story, sol.quest);
        if sol.has_part_1 {
            match_arms.push_str(&format!(
                "        ({}, {}, 1) => Some(Box::new({}::part_1)),\n",
                sol.event_or_story, sol.quest, crate_ident
            ));
        }
        if sol.has_part_2 {
            match_arms.push_str(&format!(
                "        ({}, {}, 2) => Some(Box::new({}::part_2)),\n",
                sol.event_or_story, sol.quest, crate_ident
            ));
        }
        if sol.has_part_3 {
            match_arms.push_str(&format!(
                "        ({}, {}, 3) => Some(Box::new({}::part_3)),\n",
                sol.event_or_story, sol.quest, crate_ident
            ));
        }
    }

    let lib_rs_content = format!(
        r#"// This file is automatically generated by cargo xtask. Do not edit manually.

use std::fmt::Display;

use anyhow::Result;

pub type Solution = dyn Fn(&str) -> Result<Box<dyn Display>>;

pub fn map_to_solution(event_or_story: u16, quest: u8, part: u8) -> Option<Box<Solution>> {{
    match (event_or_story, quest, part) {{
{}        _ => None,
    }}
}}
"#,
        match_arms
    );

    let src_dir = router_dir.join("src");
    fs::create_dir_all(&src_dir)?;
    fs::write(src_dir.join("lib.rs"), lib_rs_content)?;

    println!(
        "Successfully synchronised {} solution(s) in common/router",
        solutions.len()
    );
    Ok(())
}
