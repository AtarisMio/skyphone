use std::env;
use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use serde::Serialize;

use crate::cli::SkillAgent;

pub const SKILL_MD: &str = include_str!("../skills/skyphone/SKILL.md");

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum SkillInstallOutcome {
    Installed,
    Overwritten,
    SkippedExists,
    SkippedMissingAgentRoot,
}

#[derive(Debug, Clone, Serialize)]
pub struct SkillInstallEntry {
    pub path: PathBuf,
    pub outcome: SkillInstallOutcome,
}

// Unit tests install into a temporary home. Do not follow the host IDE's
// overrides outside it. CLI integration tests exercise the actual environment.
fn agent_home_override(key: &str) -> Option<PathBuf> {
    if cfg!(test) {
        return None;
    }
    env::var_os(key)
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
}

pub fn codex_home_for(home: &Path) -> PathBuf {
    agent_home_override("CODEX_HOME").unwrap_or_else(|| home.join(".codex"))
}

pub fn claude_home_for(home: &Path) -> PathBuf {
    agent_home_override("CLAUDE_CONFIG_DIR").unwrap_or_else(|| home.join(".claude"))
}

pub fn agent_root_for(agent: SkillAgent, home: &Path) -> Option<PathBuf> {
    match agent {
        SkillAgent::Codex => Some(codex_home_for(home)),
        SkillAgent::Claude => Some(claude_home_for(home)),
        SkillAgent::Agents => Some(home.join(".agents")),
        SkillAgent::All => None,
    }
}

pub fn skill_file_in_root(root: &Path) -> PathBuf {
    root.join("skills").join("skyphone").join("SKILL.md")
}

pub fn resolve_custom_skill_path(dir: &Path) -> PathBuf {
    let name = dir.file_name().and_then(|s| s.to_str()).unwrap_or("");
    match name {
        "SKILL.md" => dir.to_path_buf(),
        "skyphone" => dir.join("SKILL.md"),
        "skills" => dir.join("skyphone").join("SKILL.md"),
        ".codex" | ".claude" | ".agents" => skill_file_in_root(dir),
        _ => dir.join("SKILL.md"),
    }
}

fn write_skill_atomic(dest: &Path, force: bool) -> Result<SkillInstallOutcome> {
    if dest.exists() && !force {
        return Ok(SkillInstallOutcome::SkippedExists);
    }
    let existed = dest.exists();
    if let Some(parent) = dest.parent() {
        fs::create_dir_all(parent)
            .with_context(|| format!("failed to create {}", parent.display()))?;
    }
    let file_name = dest
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("SKILL.md");
    let tmp = dest.with_file_name(format!(".{file_name}.tmp-{}", std::process::id()));
    fs::write(&tmp, SKILL_MD).with_context(|| format!("failed to write {}", tmp.display()))?;
    fs::rename(&tmp, dest)
        .with_context(|| format!("failed to move {} into {}", tmp.display(), dest.display()))?;
    Ok(if existed {
        SkillInstallOutcome::Overwritten
    } else {
        SkillInstallOutcome::Installed
    })
}

pub fn install_skill(
    agent: SkillAgent,
    home: &Path,
    custom_dir: Option<&Path>,
    force: bool,
) -> Result<Vec<SkillInstallEntry>> {
    if let Some(dir) = custom_dir {
        let dest = resolve_custom_skill_path(dir);
        let outcome = write_skill_atomic(&dest, force)?;
        return Ok(vec![SkillInstallEntry {
            path: dest,
            outcome,
        }]);
    }

    let candidates = match agent {
        SkillAgent::All => vec![
            (codex_home_for(home), true),
            (claude_home_for(home), true),
            (home.join(".agents"), true),
        ],
        other => vec![(agent_root_for(other, home).expect("single agent"), false)],
    };

    let mut results = Vec::new();
    for (root, require_existing_root) in candidates {
        let dest = skill_file_in_root(&root);
        if require_existing_root && !root.is_dir() {
            results.push(SkillInstallEntry {
                path: dest,
                outcome: SkillInstallOutcome::SkippedMissingAgentRoot,
            });
            continue;
        }
        let outcome = write_skill_atomic(&dest, force)?;
        results.push(SkillInstallEntry {
            path: dest,
            outcome,
        });
    }
    Ok(results)
}

pub fn print_install_entries(entries: &[SkillInstallEntry]) {
    for entry in entries {
        let label = match entry.outcome {
            SkillInstallOutcome::Installed => "installed",
            SkillInstallOutcome::Overwritten => "overwritten",
            SkillInstallOutcome::SkippedExists => {
                "skipped (already exists; pass --force to overwrite)"
            }
            SkillInstallOutcome::SkippedMissingAgentRoot => "skipped (agent directory not found)",
        };
        println!("{label}: {}", entry.path.display());
    }
    if entries
        .iter()
        .all(|e| e.outcome == SkillInstallOutcome::SkippedMissingAgentRoot)
    {
        println!(
            "No existing agent directories found (~/.codex, ~/.claude, ~/.agents).\n\
             Run `skyphone skill install --agent codex` (or claude/agents) to create one explicitly, \
             or `skyphone skill install --print`."
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bundled_skill_has_frontmatter_and_playbook() {
        let skill_md = SKILL_MD.replace("\r\n", "\n");
        assert!(skill_md.starts_with("---\nname: skyphone\n"));
        assert!(skill_md.contains("description:"));
        for needle in [
            "skyphone doctor --json",
            "skyphone login --import-codex",
            "--once --max-duration 60",
            "skyphone up --voice --daemon",
            "skyphone status",
            "skyphone stop",
            "403",
            "FLAG_SECURE",
            "--no-codec-fallback",
            "skyphone nav home",
            "--speed ultrafast",
            "10x",
        ] {
            assert!(SKILL_MD.contains(needle), "SKILL.md missing {needle}");
        }
    }

    #[test]
    fn install_all_targets_only_existing_agent_roots_and_is_idempotent() {
        let tmp = tempfile::tempdir().unwrap();
        let home = tmp.path();
        fs::create_dir_all(home.join(".codex")).unwrap();
        fs::create_dir_all(home.join(".claude")).unwrap();

        let first = install_skill(SkillAgent::All, home, None, false).unwrap();
        assert_eq!(first.len(), 3);
        assert_eq!(first[0].outcome, SkillInstallOutcome::Installed);
        assert_eq!(first[1].outcome, SkillInstallOutcome::Installed);
        assert_eq!(
            first[2].outcome,
            SkillInstallOutcome::SkippedMissingAgentRoot
        );
        assert!(!home.join(".agents").exists());

        let codex_skill = skill_file_in_root(&home.join(".codex"));
        assert_eq!(fs::read_to_string(&codex_skill).unwrap(), SKILL_MD);

        fs::write(&codex_skill, "user customized skill").unwrap();
        let second = install_skill(SkillAgent::All, home, None, false).unwrap();
        assert_eq!(second[0].outcome, SkillInstallOutcome::SkippedExists);
        assert_eq!(
            fs::read_to_string(&codex_skill).unwrap(),
            "user customized skill"
        );

        let forced = install_skill(SkillAgent::Codex, home, None, true).unwrap();
        assert_eq!(forced[0].outcome, SkillInstallOutcome::Overwritten);
        assert_eq!(fs::read_to_string(&codex_skill).unwrap(), SKILL_MD);
    }

    #[test]
    fn explicit_agent_creates_missing_root_and_custom_dir_resolves() {
        let tmp = tempfile::tempdir().unwrap();
        let home = tmp.path();
        let installed = install_skill(SkillAgent::Agents, home, None, false).unwrap();
        assert_eq!(installed[0].outcome, SkillInstallOutcome::Installed);
        assert!(home.join(".agents/skills/skyphone/SKILL.md").is_file());

        let custom = home.join("my-skills-dir");
        let out = install_skill(SkillAgent::All, home, Some(&custom), false).unwrap();
        assert_eq!(out[0].path, custom.join("SKILL.md"));
        assert!(custom.join("SKILL.md").is_file());

        assert_eq!(
            resolve_custom_skill_path(Path::new("/home/u/.claude")),
            PathBuf::from("/home/u/.claude/skills/skyphone/SKILL.md")
        );
        assert_eq!(
            resolve_custom_skill_path(Path::new("/home/u/.claude/skills")),
            PathBuf::from("/home/u/.claude/skills/skyphone/SKILL.md")
        );
        assert_eq!(
            resolve_custom_skill_path(Path::new("/tmp/skyphone")),
            PathBuf::from("/tmp/skyphone/SKILL.md")
        );
    }
}
