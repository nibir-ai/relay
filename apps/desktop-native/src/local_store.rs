use std::fs::{self, File, OpenOptions, TryLockError};
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::{
    Draft, Pair, TextEdit,
    auth_profiles::{MAX_PROFILES, Profile},
    environments::{self, Environment, SavedEnvironment, Selection},
    transport::METHODS,
};

pub const MAX_DRAFTS: usize = 12;
const MAX_JSON: usize = 8 * 1024 * 1024;
const MAX_FILE: usize = MAX_JSON + 64 * 1024;
const SCHEMA: u32 = 1;
const PROFILES_JSON_LIMIT: usize = 1024 * 1024;

#[derive(Deserialize, Serialize)]
struct ProfileVault<T> {
    schema: u32,
    profiles: Vec<T>,
}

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
    #[cfg(not(windows))]
    pub fn for_current_user() -> Result<Self, &'static str> {
        Err("Session only. Protected storage is unavailable on this platform.")
    }

    #[cfg(windows)]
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
        self.write_protected("workspace.dat", &ciphertext)
            .map_err(|_| "Save failed. Your last saved workspace is unchanged.")?;
        Ok(())
    }

    pub fn load_profiles(&self) -> Result<Vec<Profile>, &'static str> {
        const ERROR: &str = "Saved auth profiles could not be opened. Their file was kept.";
        const LIMIT: u64 = (PROFILES_JSON_LIMIT + 64 * 1024) as u64;
        let file = match File::open(self.dir.join("auth-profiles.dat")) {
            Ok(file) => file,
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
            Err(_) => return Err(ERROR),
        };
        let mut bytes = Vec::new();
        file.take(LIMIT + 1)
            .read_to_end(&mut bytes)
            .map_err(|_| ERROR)?;
        if bytes.len() as u64 > LIMIT {
            return Err(ERROR);
        }
        let json = unprotect(&bytes).map_err(|_| ERROR)?;
        if json.len() > PROFILES_JSON_LIMIT {
            return Err(ERROR);
        }
        let mut vault: ProfileVault<Profile> = serde_json::from_slice(&json).map_err(|_| ERROR)?;
        let mut names = std::collections::HashSet::new();
        if vault.schema != SCHEMA
            || vault.profiles.len() > MAX_PROFILES
            || vault
                .profiles
                .iter()
                .any(|profile| !profile.valid() || !names.insert(profile.name.to_ascii_lowercase()))
        {
            return Err(ERROR);
        }
        for profile in &mut vault.profiles {
            profile.remembered = true;
        }
        Ok(vault.profiles)
    }

    pub fn save_profiles<'a>(
        &self,
        profiles: impl Iterator<Item = &'a Profile>,
    ) -> Result<(), &'static str> {
        const ERROR: &str =
            "Windows could not save the auth profiles. Previous settings were kept.";
        let json = serde_json::to_vec(&ProfileVault {
            schema: SCHEMA,
            profiles: profiles.collect(),
        })
        .map_err(|_| ERROR)?;
        if json.len() > PROFILES_JSON_LIMIT {
            return Err("The auth profiles exceed their save limit.");
        }
        let ciphertext = protect(&json).map_err(|_| ERROR)?;
        self.write_protected("auth-profiles.dat", &ciphertext)
            .map_err(|_| ERROR)
    }

    fn write_protected(&self, name: &str, ciphertext: &[u8]) -> io::Result<()> {
        let mut temporary = tempfile::NamedTempFile::new_in(&self.dir)?;
        temporary.write_all(ciphertext)?;
        temporary.as_file().sync_all()?;
        temporary.persist(self.dir.join(name))?;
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
    fn profile_choices_stay_per_tab_and_only_remembered_credentials_reopen() {
        use crate::{State, transport::Auth, workspace};
        use rune::{Env, Runtime};

        let directory = tempfile::tempdir().unwrap();
        let store = WorkspaceStore::open(directory.path()).unwrap();
        let mut state = State::open_workspace(Ok(store));
        state.draft_mut().url = TextEdit::new("https://example.test/api");
        let mut admin = Draft::new(2);
        admin.url = TextEdit::new("https://example.test/admin");
        state.drafts.push(admin);
        let mut runtime = Runtime::new(state, workspace::view, (640.0, 490.0), Env::new(true, 2.0));
        runtime.frame(0.0);
        let click = |runtime: &mut Runtime<State>, key: &str| {
            let (x, y) = runtime
                .find(key)
                .unwrap_or_else(|| panic!("{key} is visible"));
            runtime.pointer_down(x, y);
            runtime.pointer_up(x, y);
            // Settle the dropdown animation before the next click.
            runtime.frame(0.25);
            runtime.frame(0.25);
        };
        for (id, name, option, identity, secret) in [
            (1, "User", 1, "", "fixture-user"),
            (2, "Admin", 2, "fixture-admin", "fixture-password"),
        ] {
            click(&mut runtime, &format!("request-{id}"));
            click(&mut runtime, "edit-Auth");
            assert_eq!(runtime.state.editor, "Auth");
            click(&mut runtime, "auth-trigger");
            assert_eq!(runtime.state.menu, Some("auth"));
            click(&mut runtime, &format!("option{option}"));
            if !identity.is_empty() {
                click(&mut runtime, "identity");
                runtime.paste(identity);
            }
            click(&mut runtime, "secret");
            runtime.paste(secret);
            click(&mut runtime, "profile-name");
            runtime.paste(name);
            click(&mut runtime, "add-auth-profile");
            assert_eq!(runtime.state.draft().profile.as_deref(), Some(name));
            assert!(runtime.state.draft().secret.text.is_empty());
            assert!(!runtime.state.profiles[(id - 1) as usize].remembered);
        }
        click(&mut runtime, "remember-profile");
        assert!(runtime.state.profiles[1].remembered);
        click(&mut runtime, "request-1");
        assert!(matches!(
            runtime.state.prepare().unwrap().0.auth, Auth::Bearer(token) if token == "fixture-user"
        ));
        runtime.state.draft_mut().url = TextEdit::new("https://other.test/api");
        assert!(runtime.state.prepare().is_err());
        runtime.state.send();
        assert!(runtime.state.active.is_none());
        click(&mut runtime, "request-2");
        assert!(matches!(
            runtime.state.prepare().unwrap().0.auth,
            Auth::Basic(user, pass) if user == "fixture-admin" && pass == "fixture-password"
        ));
        runtime.state.save_workspace();
        let vault_path = directory.path().join("auth-profiles.dat");
        let vault = fs::read(&vault_path).unwrap();
        let workspace =
            unprotect(&fs::read(directory.path().join("workspace.dat")).unwrap()).unwrap();
        for fixture in ["fixture-user", "fixture-admin", "fixture-password"] {
            assert!(
                !vault
                    .windows(fixture.len())
                    .any(|bytes| bytes == fixture.as_bytes())
            );
            assert!(
                !workspace
                    .windows(fixture.len())
                    .any(|bytes| bytes == fixture.as_bytes())
            );
        }
        assert!(!String::from_utf8_lossy(&unprotect(&vault).unwrap()).contains("fixture-user"));
        drop(runtime);

        let store = WorkspaceStore::open(directory.path()).unwrap();
        let state = State::open_workspace(Ok(store));
        let mut runtime = Runtime::new(state, workspace::view, (640.0, 490.0), Env::new(true, 2.0));
        runtime.frame(0.0);
        assert_eq!(runtime.state.profiles.len(), 1);
        assert!(
            runtime
                .state
                .drafts
                .iter()
                .all(|draft| draft.profile.is_none())
        );
        click(&mut runtime, "request-2");
        click(&mut runtime, "edit-Auth");
        click(&mut runtime, "auth-profile-trigger");
        click(&mut runtime, "option1");
        click(&mut runtime, "remember-profile");
        assert!(
            runtime
                .state
                .store
                .as_ref()
                .unwrap()
                .load_profiles()
                .unwrap()
                .is_empty()
        );
        assert!(!runtime.state.profiles[0].remembered);
        click(&mut runtime, "remember-profile");
        click(&mut runtime, "remove-profile");
        assert!(runtime.state.profiles.is_empty());
        assert!(runtime.state.draft().profile.is_none());
        assert!(
            runtime
                .state
                .store
                .as_ref()
                .unwrap()
                .load_profiles()
                .unwrap()
                .is_empty()
        );
    }

    #[test]
    fn corrupt_profile_storage_preserves_ciphertext_and_disallows_writes() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("auth-profiles.dat");
        fs::write(&path, b"fixture damaged protected data").unwrap();
        let mut state = crate::State::open_workspace(WorkspaceStore::open(directory.path()));
        state.profiles.push(Profile {
            name: "User".into(),
            origin: "https://example.test".into(),
            auth: crate::transport::Auth::Bearer("fixture-token".into()),
            remembered: false,
        });
        state.choose_profile("User");
        state.remember_profile();
        assert!(!state.profiles[0].remembered);
        assert!(!state.profile_status.is_empty());
        assert_eq!(fs::read(path).unwrap(), b"fixture damaged protected data");
        assert!(state.store.is_some());
    }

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
