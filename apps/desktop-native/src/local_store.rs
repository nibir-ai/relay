use std::fs::{self, File, OpenOptions, TryLockError};
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::{
    Draft, Pair, TextEdit,
    environments::{self, Environment, SavedEnvironment, Selection},
    transport::METHODS,
};

pub const MAX_DRAFTS: usize = 12;
const MAX_JSON: usize = 8 * 1024 * 1024;
const MAX_FILE: usize = MAX_JSON + 64 * 1024;
const SCHEMA: u32 = 1;

#[derive(Deserialize, Serialize)]
pub struct SavedWorkspace {
    schema: u32,
    drafts: Vec<SavedDraft>,
    #[serde(default)]
    environments: Vec<SavedEnvironment>,
}

#[derive(Deserialize, Serialize)]
struct SavedDraft {
    name: String,
    collection: String,
    folder: String,
    #[serde(default)]
    environment: Option<Selection>,
    method: String,
    url: String,
    query: Vec<(String, String)>,
    headers: Vec<(String, String)>,
    body: String,
}

impl SavedWorkspace {
    pub fn capture(drafts: &[Draft], environments: &[Environment]) -> Self {
        Self {
            schema: SCHEMA,
            drafts: drafts.iter().map(SavedDraft::from).collect(),
            environments: environments.iter().map(SavedEnvironment::from).collect(),
        }
    }

    pub fn matches(&self, drafts: &[Draft], environments: &[Environment]) -> bool {
        if self.environments.len() != environments.len()
            || !self
                .environments
                .iter()
                .zip(environments)
                .all(|(saved, env)| saved.matches(env))
        {
            return false;
        }
        self.drafts.len() == drafts.len()
            && self
                .drafts
                .iter()
                .zip(drafts)
                .all(|(saved, draft)| saved.matches(draft))
    }

    pub fn restore(&self) -> Vec<Draft> {
        self.drafts
            .iter()
            .enumerate()
            .map(|(i, saved)| saved.restore(i as u64 + 1))
            .collect()
    }

    pub fn restore_environments(&self) -> Vec<Environment> {
        self.environments
            .iter()
            .map(SavedEnvironment::restore)
            .collect()
    }

    fn validate(&self) -> Result<(), &'static str> {
        if self.schema != SCHEMA {
            return Err("This workspace version is unsupported.");
        }
        let mut selections = std::collections::HashSet::new();
        if self.environments.len() > environments::MAX_ENVIRONMENTS
            || self.environments.iter().any(|env| {
                let selection = env.selection();
                !env.valid() || !selections.insert((&selection.collection, &selection.name))
            })
            || self.drafts.is_empty()
            || self.drafts.len() > MAX_DRAFTS
            || self.drafts.iter().any(|draft| {
                !METHODS.contains(&draft.method.as_str())
                    || draft
                        .environment
                        .as_ref()
                        .is_some_and(|value| !value.valid())
                    || draft.query.len() > 100
                    || draft.headers.len() > 100
            })
        {
            return Err("The saved workspace is invalid.");
        }
        Ok(())
    }
}

impl From<&Draft> for SavedDraft {
    fn from(draft: &Draft) -> Self {
        // The Auth inputs, captures and result history are intentionally absent from the schema.
        let pairs = |rows: &[Pair]| {
            rows.iter()
                .map(|row| (row.name.text.clone(), row.value.text.clone()))
                .collect()
        };
        Self {
            name: draft.name.text.clone(),
            collection: draft.collection.text.clone(),
            folder: draft.folder.text.clone(),
            environment: draft.environment.clone(),
            method: draft.method.clone(),
            url: draft.url.text.clone(),
            query: pairs(&draft.query),
            headers: pairs(&draft.headers),
            body: draft.body.text.clone(),
        }
    }
}

impl SavedDraft {
    fn matches(&self, draft: &Draft) -> bool {
        fn pairs_match(saved: &[(String, String)], draft: &[Pair]) -> bool {
            saved.len() == draft.len()
                && saved.iter().zip(draft).all(|((name, value), pair)| {
                    pair.name.text == *name && pair.value.text == *value
                })
        }
        self.name == draft.name.text
            && self.collection == draft.collection.text
            && self.folder == draft.folder.text
            && self.environment == draft.environment
            && self.method == draft.method
            && self.url == draft.url.text
            && self.body == draft.body.text
            && pairs_match(&self.query, &draft.query)
            && pairs_match(&self.headers, &draft.headers)
    }

    fn restore(&self, id: u64) -> Draft {
        let mut draft = Draft::new(id);
        draft.name = TextEdit::new(&self.name);
        draft.collection = TextEdit::new(&self.collection);
        draft.folder = TextEdit::new(&self.folder);
        draft.environment = self.environment.clone();
        draft.method = self.method.clone();
        draft.url = TextEdit::new(&self.url);
        draft.query = self.query.iter().map(|(k, v)| Pair::new(k, v)).collect();
        draft.headers = self.headers.iter().map(|(k, v)| Pair::new(k, v)).collect();
        draft.body = TextEdit::new(&self.body);
        draft
    }
}

pub struct WorkspaceStore {
    dir: PathBuf,
    _lock: File,
}

impl WorkspaceStore {
    pub fn for_current_user() -> Result<Self, &'static str> {
        let root = std::env::var_os("LOCALAPPDATA").ok_or("Local app data is unavailable.")?;
        let dir = PathBuf::from(root);
        if !dir.is_absolute() {
            return Err("Local app data is unavailable.");
        }
        Self::open(&dir.join("Relay").join("Desktop"))
    }

    fn open(dir: &Path) -> Result<Self, &'static str> {
        fs::create_dir_all(dir).map_err(|_| "Local storage is unavailable.")?;
        let lock = OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .open(dir.join("workspace.lock"))
            .map_err(|_| "Local storage is unavailable.")?;
        lock.try_lock().map_err(|error| match error {
            TryLockError::WouldBlock => "Workspace is open in another window.",
            TryLockError::Error(_) => "Local storage is unavailable.",
        })?;
        Ok(Self {
            dir: dir.into(),
            _lock: lock,
        })
    }

    pub fn load(&self) -> Result<Option<SavedWorkspace>, &'static str> {
        let file = match File::open(self.dir.join("workspace.dat")) {
            Ok(file) => file,
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
            Err(_) => return Err("The saved workspace could not be opened."),
        };
        let mut bytes = Vec::new();
        file.take(MAX_FILE as u64 + 1)
            .read_to_end(&mut bytes)
            .map_err(|_| "The saved workspace could not be read.")?;
        if bytes.len() > MAX_FILE {
            return Err("The saved workspace exceeds its size limit.");
        }
        let json = unprotect(&bytes)?;
        let workspace: SavedWorkspace =
            serde_json::from_slice(&json).map_err(|_| "The saved workspace is invalid.")?;
        workspace.validate()?;
        Ok(Some(workspace))
    }

    pub fn save(&self, workspace: &SavedWorkspace) -> Result<(), &'static str> {
        workspace.validate()?;
        let json =
            serde_json::to_vec(workspace).map_err(|_| "The workspace could not be encoded.")?;
        if json.len() > MAX_JSON {
            return Err("The workspace exceeds the 8 MiB save limit.");
        }
        let ciphertext = protect(&json)?;
        let write_error = |_| "Save failed. Your last saved workspace is unchanged.";
        let mut temporary = tempfile::NamedTempFile::new_in(&self.dir).map_err(write_error)?;
        temporary.write_all(&ciphertext).map_err(write_error)?;
        temporary.as_file().sync_all().map_err(write_error)?;
        temporary
            .persist(self.dir.join("workspace.dat"))
            .map_err(|_| "Save failed. Your last saved workspace is unchanged.")?;
        Ok(())
    }
}

#[cfg(windows)]
fn protect(bytes: &[u8]) -> Result<Vec<u8>, &'static str> {
    windows_dpapi::encrypt_data(bytes, windows_dpapi::Scope::User, None)
        .map_err(|_| "Windows could not protect this workspace.")
}

#[cfg(windows)]
fn unprotect(bytes: &[u8]) -> Result<Vec<u8>, &'static str> {
    windows_dpapi::decrypt_data(bytes, windows_dpapi::Scope::User, None)
        .map_err(|_| "Windows could not open this protected workspace.")
}

#[cfg(not(windows))]
fn protect(_: &[u8]) -> Result<Vec<u8>, &'static str> {
    Err("Secure workspace storage requires Windows.")
}

#[cfg(not(windows))]
fn unprotect(_: &[u8]) -> Result<Vec<u8>, &'static str> {
    Err("Secure workspace storage requires Windows.")
}

#[cfg(all(windows, test))]
mod tests {
    use super::*;

    #[test]
    fn saved_workspace_round_trips_without_session_auth_and_is_encrypted() {
        let directory = tempfile::tempdir().unwrap();
        let store = WorkspaceStore::open(directory.path()).unwrap();
        assert!(store.load().unwrap().is_none());
        assert_eq!(
            WorkspaceStore::open(directory.path()).err(),
            Some("Workspace is open in another window.")
        );

        let mut draft = Draft::new(42);
        draft.name = TextEdit::new("Invoice");
        draft.collection = TextEdit::new("Billing");
        draft.folder = TextEdit::new("Invoices");
        draft.method = "POST".into();
        draft.url = TextEdit::new("https://example.invalid/invoices?secret=embedded-fixture");
        draft.headers = vec![Pair::new("X-Custom-Secret", "fixture-header")];
        draft.query = vec![Pair::new("tag", "one"), Pair::new("tag", "two")];
        draft.body = TextEdit::new("fixture-body");
        draft.auth = "Basic".into();
        draft.identity = TextEdit::new("fixture-account");
        draft.secret = TextEdit::new("fixture-password").secure();

        let mut drafts = vec![draft];
        let saved = SavedWorkspace::capture(&drafts, &[]);
        store.save(&saved).unwrap();
        let file = directory.path().join("workspace.dat");
        let bytes = fs::read(&file).unwrap();
        for cleartext in [
            b"Invoice".as_slice(),
            b"embedded-fixture",
            b"fixture-header",
            b"fixture-body",
        ] {
            assert!(
                !bytes
                    .windows(cleartext.len())
                    .any(|window| window == cleartext)
            );
        }
        let decoded = unprotect(&bytes).unwrap();
        for excluded in ["fixture-account", "fixture-password", "auth", "response"] {
            assert!(!String::from_utf8_lossy(&decoded).contains(excluded));
        }

        drafts[0].name = TextEdit::new("New name");
        assert!(!saved.matches(&drafts, &[]));
        store.save(&SavedWorkspace::capture(&drafts, &[])).unwrap();
        drop(store);

        let store = WorkspaceStore::open(directory.path()).unwrap();
        let reopened = store.load().unwrap().unwrap();
        assert!(reopened.matches(&drafts, &[]));
        let restored = reopened.restore();
        assert_eq!(restored[0].auth, "None");
        assert!(restored[0].identity.text.is_empty() && restored[0].secret.text.is_empty());
        assert!(restored[0].response.is_none());
        assert_eq!(restored[0].query.len(), 2);

        drafts[0].body = TextEdit::new("x".repeat(MAX_JSON));
        let before = fs::read(&file).unwrap();
        assert_eq!(
            store.save(&SavedWorkspace::capture(&drafts, &[])),
            Err("The workspace exceeds the 8 MiB save limit.")
        );
        assert_eq!(fs::read(file).unwrap(), before);
    }

    #[test]
    fn organize_and_save_are_reachable_in_the_minimum_window() {
        use crate::{State, workspace};
        use rune::{Env, Runtime};

        let directory = tempfile::tempdir().unwrap();
        let state = State::open_workspace(WorkspaceStore::open(directory.path()));
        let mut runtime = Runtime::new(state, workspace::view, (640.0, 490.0), Env::new(true, 2.0));
        runtime.frame(0.0);
        assert_eq!(runtime.state.workspace_status(), "Unsaved workspace");
        let click = |runtime: &mut Runtime<State>, key| {
            let (x, y) = runtime.find(key).unwrap();
            runtime.pointer_down(x, y);
            runtime.pointer_up(x, y);
            runtime.frame(0.0);
        };
        click(&mut runtime, "edit-Organize");
        assert!(runtime.find("collection-name").is_some());
        assert!(runtime.find("folder-name").is_some());
        runtime.state.draft_mut().collection = TextEdit::new("Billing");
        runtime.state.draft_mut().folder = TextEdit::new("Invoices");
        runtime.frame(0.0);
        click(&mut runtime, "save-workspace");
        assert_eq!(runtime.state.workspace_status(), "Saved on this device");
        click(&mut runtime, "new");
        assert_eq!(runtime.state.draft().folder.text, "Invoices");
        assert_eq!(runtime.state.workspace_status(), "Unsaved workspace");
    }

    #[test]
    fn saves_public_variables_without_saving_private_values_and_reads_original_schema() {
        let directory = tempfile::tempdir().unwrap();
        let store = WorkspaceStore::open(directory.path()).unwrap();
        let selection = Selection {
            collection: "Catalog".into(),
            name: "Local".into(),
        };
        let mut draft = Draft::new(1);
        draft.environment = Some(selection.clone());
        let workspace = SavedWorkspace::capture(
            &[draft],
            &[Environment {
                selection,
                variables: vec![
                    environments::Variable {
                        name: TextEdit::new("base"),
                        value: TextEdit::new("http://localhost"),
                        private: false,
                    },
                    environments::Variable {
                        name: TextEdit::new("key"),
                        value: TextEdit::new("private-session-fixture").secure(),
                        private: true,
                    },
                ],
            }],
        );
        store.save(&workspace).unwrap();
        let path = directory.path().join("workspace.dat");
        let decoded = unprotect(&fs::read(&path).unwrap()).unwrap();
        assert!(!String::from_utf8_lossy(&decoded).contains("private-session-fixture"));
        let reopened = store.load().unwrap().unwrap();
        let variables = reopened.restore_environments().pop().unwrap().variables;
        assert_eq!(variables[0].value.text, "http://localhost");
        assert!(variables[1].private && variables[1].value.text.is_empty());
        assert_eq!(
            reopened.restore()[0].environment.as_ref().unwrap().name,
            "Local"
        );
        let mut previous =
            serde_json::to_value(SavedWorkspace::capture(&[Draft::new(1)], &[])).unwrap();
        previous.as_object_mut().unwrap().remove("environments");
        previous["drafts"][0]
            .as_object_mut()
            .unwrap()
            .remove("environment");
        fs::write(
            &path,
            protect(&serde_json::to_vec(&previous).unwrap()).unwrap(),
        )
        .unwrap();
        let loaded = store.load().unwrap().unwrap();
        assert!(loaded.restore_environments().is_empty());
        assert!(loaded.restore()[0].environment.is_none());
    }

    #[test]
    fn unknown_schema_and_damaged_files_disable_saving_on_startup() {
        let directory = tempfile::tempdir().unwrap();
        let file = directory.path().join("workspace.dat");
        let mut workspace = SavedWorkspace::capture(&[Draft::new(1)], &[]);
        workspace.schema += 1;
        let newer = protect(&serde_json::to_vec(&workspace).unwrap()).unwrap();
        for bytes in [newer.as_slice(), b"damaged file"] {
            fs::write(&file, bytes).unwrap();
            let state = crate::State::open_workspace(WorkspaceStore::open(directory.path()));
            assert!(state.store.is_none());
            assert!(!state.storage_error.is_empty());
            assert_eq!(fs::read(&file).unwrap(), bytes);
        }
    }
}
