use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use git2::{DiffFormat, DiffOptions, ObjectType, Repository, Signature, Status, StatusOptions};

#[derive(Clone, Debug)]
pub struct ChangedFile {
    pub path: String,
    pub status: Status,
}

#[derive(Clone, Debug)]
pub enum DiffKind {
    Header,
    Context,
    Add,
    Remove,
}

#[derive(Clone, Debug)]
pub struct DiffLine {
    pub kind: DiffKind,
    pub text: String,
    pub old_lineno: Option<u32>,
    pub new_lineno: Option<u32>,
}

pub struct GitRepo {
    repo: Repository,
}

impl GitRepo {
    pub fn open(path: PathBuf) -> Result<Self> {
        let repo = Repository::discover(&path)
            .with_context(|| format!("No Git repo found from {}", path.display()))?;
        repo.workdir()
            .context("Bare repositories are not supported")?;
        Ok(Self { repo })
    }

    pub fn branch_name(&self) -> String {
        self.repo
            .head()
            .ok()
            .and_then(|head| head.shorthand().map(ToOwned::to_owned))
            .unwrap_or_else(|| "DETACHED".to_string())
    }

    pub fn changed_files(&self) -> Result<Vec<ChangedFile>> {
        let mut opts = StatusOptions::new();
        opts.include_untracked(true)
            .renames_head_to_index(true)
            .renames_index_to_workdir(true)
            .recurse_untracked_dirs(true);

        let statuses = self.repo.statuses(Some(&mut opts))?;
        let mut files = Vec::with_capacity(statuses.len());
        for entry in statuses.iter() {
            if let Some(path) = entry.path() {
                files.push(ChangedFile {
                    path: path.to_string(),
                    status: entry.status(),
                });
            }
        }
        files.sort_by(|a, b| a.path.cmp(&b.path));
        Ok(files)
    }

    pub fn stage(&self, path: &str) -> Result<()> {
        let mut index = self.repo.index()?;
        index.add_path(Path::new(path))?;
        index.write()?;
        Ok(())
    }

    pub fn unstage(&self, path: &str) -> Result<()> {
        self.repo.reset_default(None, [Path::new(path)])?;
        Ok(())
    }

    pub fn file_diff(&self, path: &str) -> Result<Vec<DiffLine>> {
        let mut opts = DiffOptions::new();
        opts.pathspec(path).context_lines(100_000);

        let mut lines = Vec::new();
        let head_tree = self
            .repo
            .head()
            .ok()
            .and_then(|h| h.peel(ObjectType::Commit).ok())
            .and_then(|obj| obj.into_commit().ok())
            .and_then(|commit| commit.tree().ok());

        let diff = self
            .repo
            .diff_tree_to_workdir_with_index(head_tree.as_ref(), Some(&mut opts))
            .context("Failed generating diff")?;

        diff.print(DiffFormat::Patch, |_delta, _hunk, line| {
            let origin = line.origin();
            let kind = match origin {
                '+' => DiffKind::Add,
                '-' => DiffKind::Remove,
                ' ' => DiffKind::Context,
                _ => DiffKind::Header,
            };
            lines.push(DiffLine {
                kind,
                text: String::from_utf8_lossy(line.content())
                    .trim_end()
                    .to_string(),
                old_lineno: line.old_lineno(),
                new_lineno: line.new_lineno(),
            });
            true
        })?;

        Ok(lines)
    }

    pub fn discard(&self, path: &str) -> Result<()> {
        let mut checkout = git2::build::CheckoutBuilder::new();
        checkout.force().path(path);
        self.repo.checkout_head(Some(&mut checkout))?;
        Ok(())
    }

    pub fn commit_all_staged(&self, message: &str) -> Result<()> {
        let mut index = self.repo.index()?;
        let tree_id = index.write_tree()?;
        let tree = self.repo.find_tree(tree_id)?;

        let sig = self
            .repo
            .signature()
            .or_else(|_| Signature::now("ezgit", "ezgit@local"))?;

        let parent = self
            .repo
            .head()
            .ok()
            .and_then(|h| h.target())
            .and_then(|oid| self.repo.find_commit(oid).ok());

        if let Some(parent) = parent {
            self.repo
                .commit(Some("HEAD"), &sig, &sig, message, &tree, &[&parent])?;
        } else {
            self.repo
                .commit(Some("HEAD"), &sig, &sig, message, &tree, &[])?;
        }

        Ok(())
    }
}

pub fn status_badge(status: Status) -> &'static str {
    if status.is_index_new() || status.is_wt_new() {
        "??"
    } else if status.is_index_modified() || status.is_wt_modified() {
        "M"
    } else if status.is_index_deleted() || status.is_wt_deleted() {
        "D"
    } else if status.is_index_renamed() || status.is_wt_renamed() {
        "R"
    } else {
        "U"
    }
}
