#![forbid(unsafe_code)]
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod auth_profiles;
mod environments;
mod local_store;
mod postman;
mod response_body;
mod transport;
mod workspace;

use auth_profiles::{MAX_PROFILES, Profile, TAB_AUTH};
use environments::{Environment, Resolver, Selection, Variable};
use local_store::{MAX_DRAFTS, SavedWorkspace, WorkspaceStore};
use rune::{AppSpec, Key, KeyEvent, Latest, TextEdit, Tx};
use tokio::sync::oneshot;
use transport::{Auth, Request, Response};

const THEMES: &[&str] = &[
    "Midnight Glass",
    "Everblush",
    "One Dark",
    "Gruvbox",
    "Nord",
    "Cobalt Glass",
];
const AUTH: &[&str] = &["None", "Bearer", "Basic", "API key"];
const EDITORS: &[&str] = &[
    "Parameters",
    "Headers",
    "Body",
    "Auth",
    "Preview",
    "Organize",
];

#[derive(Clone, Copy, PartialEq, Eq)]
enum ResponseView {
    Body,
    Raw,
    Headers,
}

impl ResponseView {
    fn label(self) -> &'static str {
        match self {
            Self::Body => "Body",
            Self::Raw => "Raw",
            Self::Headers => "Headers",
        }
    }
}

struct Pair {
    name: TextEdit,
    value: TextEdit,
}

impl Pair {
    fn new(name: &str, value: &str) -> Self {
        Self {
            name: TextEdit::new(name),
            value: TextEdit::new(value),
        }
    }
}

struct RecentResult {
    draft_id: u64,
    title: String,
    method: String,
    status: u16,
    elapsed_ms: u128,
}

struct Draft {
    id: u64,
    name: TextEdit,
    collection: TextEdit,
    folder: TextEdit,
    environment: Option<Selection>,
    method: String,
    url: TextEdit,
    query: Vec<Pair>,
    headers: Vec<Pair>,
    body: TextEdit,
    profile: Option<String>,
    auth: String,
    identity: TextEdit,
    secret: TextEdit,
    response: Option<Response>,
    outcome: String,
}

impl Draft {
    fn new(id: u64) -> Self {
        Self {
            id,
            name: TextEdit::new(""),
            collection: TextEdit::new(""),
            folder: TextEdit::new(""),
            environment: None,
            method: "GET".into(),
            url: TextEdit::new(""),
            query: vec![Pair::new("", "")],
            headers: vec![Pair::new("Accept", "application/json")],
            body: TextEdit::new(""),
            profile: None,
            auth: "None".into(),
            identity: TextEdit::new(""),
            secret: TextEdit::new("").secure(),
            response: None,
            outcome: String::new(),
        }
    }

    fn title(&self) -> String {
        let title = self.name.text.trim();
        if title.is_empty() {
            format!("Request {}", self.id)
        } else {
            title.to_owned()
        }
    }

    #[cfg(test)]
    fn request(&self) -> Result<Request, String> {
        Ok(self.prepare(&[], None)?.0)
    }

    fn resolver<'a>(&self, environments: &'a [Environment]) -> Result<Resolver<'a>, String> {
        let environment = match &self.environment {
            Some(selection) if selection.collection != self.collection.text.trim() => {
                return Err("Choose an environment for this collection in Organize.".into());
            }
            Some(selection) => Some(
                environments
                    .iter()
                    .find(|env| &env.selection == selection)
                    .ok_or("The selected environment is unavailable. Choose one in Organize.")?,
            ),
            None => None,
        };
        Ok(Resolver::new(environment))
    }

    fn inline_auth(&self) -> Result<Auth, String> {
        let identity = self.identity.text.trim();
        let secret = self.secret.text.as_str();
        match self.auth.as_str() {
            "None" => Ok(Auth::None),
            "Bearer" if !secret.trim().is_empty() => Ok(Auth::Bearer(secret.into())),
            "Basic" if !identity.is_empty() => Ok(Auth::Basic(identity.into(), secret.into())),
            "API key" if !identity.is_empty() && !secret.is_empty() => {
                Ok(Auth::ApiKey(identity.into(), secret.into()))
            }
            _ => Err("Fill in the authentication fields before sending.".into()),
        }
    }

    fn clear_inline_auth(&mut self) {
        self.auth = "None".into();
        self.identity = TextEdit::new("");
        self.secret = TextEdit::new("").secure();
    }

    fn prepare(
        &self,
        environments: &[Environment],
        profile: Option<&Profile>,
    ) -> Result<(Request, bool), String> {
        let mut resolver = self.resolver(environments)?;
        let url = resolver.expand(&self.url.text, 8192)?;
        let auth = if self.profile.is_some() {
            let profile = profile.ok_or("Choose an available auth profile.")?;
            if transport::request_origin(&url)? != profile.origin {
                return Err("This auth profile belongs to a different request origin.".into());
            }
            profile.auth.clone()
        } else {
            self.inline_auth()?
        };
        let query = resolve_pairs(&mut resolver, &self.query, 8192)?;
        let private_url = resolver.used_private;
        let headers = resolve_pairs(&mut resolver, &self.headers, 32768)?;
        let body = if matches!(self.method.as_str(), "GET" | "HEAD") {
            String::new()
        } else {
            resolver.expand(&self.body.text, transport::BODY_LIMIT)?
        };
        Ok((
            Request {
                method: self.method.clone(),
                url,
                query,
                headers,
                body,
                auth,
            },
            private_url,
        ))
    }
}

fn resolve_pairs(
    resolver: &mut Resolver,
    rows: &[Pair],
    limit: usize,
) -> Result<Vec<(String, String)>, String> {
    let mut remaining = limit;
    rows.iter()
        .filter(|row| !row.name.text.trim().is_empty() || !row.value.text.is_empty())
        .map(|row| {
            let name = resolver.expand(&row.name.text, remaining)?;
            remaining -= name.len();
            let value = resolver.expand(&row.value.text, remaining)?;
            remaining -= value.len();
            Ok((name, value))
        })
        .collect()
}

struct State {
    drafts: Vec<Draft>,
    selected: usize,
    next_id: u64,
    theme: String,
    menu: Option<&'static str>,
    editor: &'static str,
    response_view: ResponseView,
    response_focused: bool,
    job: Latest<(u64, String, Result<Response, String>)>,
    active: Option<(u64, Option<oneshot::Sender<()>>)>,
    history: Vec<RecentResult>,
    notice: String,
    import_open: bool,
    collections_open: bool,
    import_text: TextEdit,
    import_status: String,
    store: Option<WorkspaceStore>,
    saved: Option<SavedWorkspace>,
    storage_error: String,
    environments: Vec<Environment>,
    environment_open: bool,
    environment_name: TextEdit,
    environment_status: String,
    confirm_environment_removal: bool,
    profiles: Vec<Profile>,
    profile_name: TextEdit,
    profile_status: String,
    profile_storage_error: Option<&'static str>,
}

impl Default for State {
    fn default() -> Self {
        Self {
            drafts: vec![Draft::new(1)],
            selected: 0,
            next_id: 2,
            theme: "Midnight Glass".into(),
            menu: None,
            editor: EDITORS[0],
            response_view: ResponseView::Body,
            response_focused: false,
            job: Latest::default(),
            active: None,
            history: Vec::new(),
            notice: String::new(),
            import_open: false,
            collections_open: false,
            import_text: TextEdit::new("").secure(),
            import_status: String::new(),
            store: None,
            saved: None,
            storage_error: String::new(),
            environments: Vec::new(),
            environment_open: false,
            environment_name: TextEdit::new(""),
            environment_status: String::new(),
            confirm_environment_removal: false,
            profiles: Vec::new(),
            profile_name: TextEdit::new(""),
            profile_status: String::new(),
            profile_storage_error: None,
        }
    }
}

impl State {
    fn open_workspace(store: Result<WorkspaceStore, &'static str>) -> Self {
        let mut state = Self::default();
        match store.and_then(|store| Ok((store.load()?, store))) {
            Ok((saved, store)) => {
                if let Some(workspace) = &saved {
                    state.drafts = workspace.restore();
                    state.environments = workspace.restore_environments();
                    state.next_id = state.drafts.len() as u64 + 1;
                }
                state.saved = saved;
                match store.load_profiles() {
                    Ok(profiles) => state.profiles = profiles,
                    Err(error) => state.profile_storage_error = Some(error),
                }
                state.store = Some(store);
            }
            Err(error) => state.storage_error = error.into(),
        }
        state
    }

    fn save_workspace(&mut self) {
        let Some(store) = &self.store else { return };
        let snapshot = SavedWorkspace::capture(&self.drafts, &self.environments);
        match store.save(&snapshot) {
            Ok(()) => {
                self.saved = Some(snapshot);
                self.storage_error.clear();
            }
            Err(error) => self.storage_error = error.into(),
        }
    }

    fn workspace_status(&self) -> &str {
        if !self.storage_error.is_empty() {
            &self.storage_error
        } else if self
            .saved
            .as_ref()
            .is_some_and(|saved| saved.matches(&self.drafts, &self.environments))
        {
            "Saved on this device"
        } else {
            "Unsaved workspace"
        }
    }

    fn draft(&self) -> &Draft {
        &self.drafts[self.selected]
    }
    fn draft_mut(&mut self) -> &mut Draft {
        &mut self.drafts[self.selected]
    }

    fn profile_index(&self) -> Option<usize> {
        let name = self.draft().profile.as_deref()?;
        self.profiles
            .iter()
            .position(|profile| profile.name == name)
    }

    fn profile(&self) -> Option<&Profile> {
        self.profile_index().map(|index| &self.profiles[index])
    }

    fn auth_label(&self) -> &str {
        self.profile()
            .map_or(self.draft().auth.as_str(), |profile| profile.auth.label())
    }

    fn prepare(&self) -> Result<(Request, bool), String> {
        self.draft().prepare(&self.environments, self.profile())
    }

    fn choose_profile(&mut self, name: &str) {
        self.menu = None;
        self.profile_status.clear();
        let draft = self.draft_mut();
        let next = (name != TAB_AUTH).then(|| name.to_string());
        if draft.profile != next {
            draft.clear_inline_auth();
            draft.profile = next;
        }
    }

    fn add_profile(&mut self, tx: &mut Tx) {
        let name = self.profile_name.text.trim().to_string();
        let result = (|| -> Result<Profile, String> {
            if !auth_profiles::valid_name(&name) {
                return Err("Choose a profile name of up to 64 bytes.".into());
            }
            if self
                .profiles
                .iter()
                .any(|profile| profile.name.eq_ignore_ascii_case(&name))
            {
                return Err("An auth profile already uses that name.".into());
            }
            if self.profiles.len() >= MAX_PROFILES {
                return Err("This workspace can hold up to 16 auth profiles.".into());
            }
            let draft = self.draft();
            let mut resolver = draft.resolver(&self.environments)?;
            let url = resolver.expand(&draft.url.text, 8192)?;
            if resolver.used_private {
                return Err(
                    "Use a URL without private variables to create an auth profile.".into(),
                );
            }
            let origin = transport::request_origin(&url)?;
            let auth = draft.inline_auth()?;
            transport::validate_profile_auth(&auth)?;
            Ok(Profile {
                name: name.clone(),
                origin,
                auth,
                remembered: false,
            })
        })();
        match result {
            Ok(profile) => {
                self.profiles.push(profile);
                self.choose_profile(&name);
                self.profile_name = TextEdit::new("");
                tx.focus_when_shown("auth-profile-trigger", true);
            }
            Err(error) => self.profile_status = error,
        }
    }

    fn profile_store(&self) -> Result<&WorkspaceStore, &'static str> {
        if let Some(error) = self.profile_storage_error {
            return Err(error);
        }
        self.store
            .as_ref()
            .ok_or("Secure storage is unavailable. Use auth profiles for this session.")
    }

    fn remember_profile(&mut self) {
        let Some(index) = self.profile_index() else {
            return;
        };
        let remember = !self.profiles[index].remembered;
        let result = self.profile_store().and_then(|store| {
            store.save_profiles(self.profiles.iter().enumerate().filter_map(|(i, profile)| {
                (if i == index {
                    remember
                } else {
                    profile.remembered
                })
                .then_some(profile)
            }))
        });
        match result {
            Ok(()) => {
                self.profiles[index].remembered = remember;
                self.profile_status.clear();
            }
            Err(error) => self.profile_status = error.into(),
        }
    }

    fn remove_profile(&mut self, tx: &mut Tx) {
        let Some(index) = self.profile_index() else {
            return;
        };
        if self.profiles[index].remembered {
            let result = self.profile_store().and_then(|store| {
                store.save_profiles(self.profiles.iter().enumerate().filter_map(|(i, profile)| {
                    (i != index && profile.remembered).then_some(profile)
                }))
            });
            if let Err(error) = result {
                self.profile_status = error.into();
                return;
            }
        }
        let removed = self.profiles.remove(index);
        for draft in &mut self.drafts {
            if draft.profile.as_ref() == Some(&removed.name) {
                draft.profile = None;
            }
        }
        self.profile_status = "Auth profile removed.".into();
        tx.focus_when_shown("auth-profile-trigger", true);
    }

    fn choose_environment(&mut self, name: &str) {
        self.menu = None;
        let draft = self.draft_mut();
        draft.environment = (name != environments::NONE).then(|| Selection {
            collection: draft.collection.text.trim().into(),
            name: name.into(),
        });
        self.environment_status.clear();
        self.confirm_environment_removal = false;
    }

    fn environment_index(&self) -> Option<usize> {
        let draft = self.draft();
        let selection = draft.environment.as_ref()?;
        if selection.collection != draft.collection.text.trim() {
            return None;
        }
        self.environments
            .iter()
            .position(|env| &env.selection == selection)
    }

    fn create_environment(&mut self, tx: &mut Tx) {
        let selection = Selection {
            collection: self.draft().collection.text.trim().into(),
            name: self.environment_name.text.trim().into(),
        };
        if !selection.valid() {
            self.environment_status =
                "Use distinct names of up to 64 bytes for the collection and environment.".into();
        } else if self
            .environments
            .iter()
            .any(|env| env.selection == selection)
        {
            self.environment_status = "That environment already exists in this collection.".into();
        } else if self.environments.len() == environments::MAX_ENVIRONMENTS {
            self.environment_status = "This workspace can hold up to 32 environments.".into();
        } else {
            self.choose_environment(&selection.name);
            self.environments.push(Environment {
                selection,
                variables: vec![Variable::new()],
            });
            self.environment_name = TextEdit::new("");
            tx.focus_when_shown("variable-name-0", true);
        }
    }

    fn remove_environment(&mut self, tx: &mut Tx) {
        if let Some(index) = self.environment_index() {
            let removed = self.environments.remove(index);
            for draft in &mut self.drafts {
                if draft.environment.as_ref() == Some(&removed.selection) {
                    draft.environment = None;
                }
            }
        }
        self.confirm_environment_removal = false;
        tx.focus("environment-trigger", true);
    }

    fn open_environments(&mut self, tx: &mut Tx) {
        self.environment_open = true;
        self.confirm_environment_removal = false;
        self.environment_name = TextEdit::new("");
        self.environment_status.clear();
        tx.focus_when_shown("new-environment-name", true);
    }

    fn close_environments(&mut self, tx: &mut Tx) {
        self.environment_open = false;
        self.menu = None;
        tx.focus_when_shown("manage-environments", true);
    }

    fn active_draft_index(&self) -> Option<usize> {
        let (id, _) = self.active.as_ref()?;
        self.drafts.iter().position(|draft| draft.id == *id)
    }

    fn show_active_draft(&mut self) {
        if let Some(index) = self.active_draft_index() {
            self.select(index);
        }
    }

    fn new_draft(&mut self, tx: &mut Tx) {
        if self.drafts.len() >= MAX_DRAFTS {
            return;
        }
        let mut draft = Draft::new(self.next_id);
        draft.collection = TextEdit::new(&self.draft().collection.text);
        draft.folder = TextEdit::new(&self.draft().folder.text);
        self.drafts.push(draft);
        self.next_id += 1;
        self.select(self.drafts.len() - 1);
        tx.focus_when_shown("url", true);
    }

    fn select(&mut self, index: usize) {
        self.collections_open = false;
        if self.import_open {
            self.cancel_import();
        }
        self.environment_open = false;
        self.menu = None;
        self.selected = index;
        self.response_focused = false;
        self.editor = EDITORS[0];
        self.response_view = ResponseView::Body;
        self.notice.clear();
        self.profile_name = TextEdit::new("");
        self.profile_status.clear();
    }

    fn close_draft(&mut self, tx: &mut Tx) {
        if self.drafts.len() == 1
            || self
                .active
                .as_ref()
                .is_some_and(|(id, _)| *id == self.draft().id)
        {
            return;
        }
        self.drafts.remove(self.selected);
        self.select(self.selected.min(self.drafts.len() - 1));
        tx.focus_when_shown(format!("request-{}", self.draft().id), true);
    }

    fn send(&mut self) {
        if self.active.is_some()
            || self.import_open
            || self.environment_open
            || self.collections_open
        {
            return;
        }
        self.notice.clear();
        self.response_view = ResponseView::Body;
        let prepared = self.prepare();
        let draft = self.draft_mut();
        draft.response = None;
        draft.outcome.clear();
        let request = match prepared {
            Ok((request, _)) => request,
            Err(error) => {
                draft.outcome = error;
                return;
            }
        };
        let id = draft.id;
        let method = request.method.clone();
        let (send, receive) = oneshot::channel();
        self.active = Some((id, Some(send)));
        self.job
            .request((request, receive), move |(request, receive)| {
                (id, method, transport::execute(request, receive))
            });
    }

    fn cancel(&mut self) {
        if let Some((_, sender)) = &mut self.active {
            if let Some(sender) = sender.take() {
                let _ = sender.send(());
            }
        }
    }

    fn poll(&mut self) -> bool {
        let Some((id, method, result)) = self.job.take() else {
            return false;
        };
        self.active = None;
        if let Some(draft) = self.drafts.iter_mut().find(|draft| draft.id == id) {
            match result {
                Ok(response) => {
                    self.history.insert(
                        0,
                        RecentResult {
                            draft_id: id,
                            title: draft.title(),
                            method,
                            status: response.status,
                            elapsed_ms: response.elapsed_ms,
                        },
                    );
                    self.history.truncate(12);
                    draft.outcome.clear();
                    draft.response = Some(response);
                }
                Err(error) => draft.outcome = error,
            }
        }
        true
    }

    fn copy_response(&mut self) {
        let Some(response) = &self.draft().response else {
            return;
        };
        let content = if self.response_view == ResponseView::Headers {
            &response.headers
        } else {
            &response.body
        };
        self.notice = if arboard::Clipboard::new()
            .and_then(|mut board| board.set_text(content.clone()))
            .is_ok()
        {
            "Copied".into()
        } else {
            "Clipboard unavailable".into()
        };
    }

    fn open_import(&mut self, tx: &mut Tx) {
        self.collections_open = false;
        self.environment_open = false;
        self.import_open = true;
        self.import_status.clear();
        tx.focus_when_shown("Postman collection", true);
    }

    fn cancel_import(&mut self) {
        self.import_open = false;
        self.import_text = TextEdit::new("").secure();
    }

    fn dismiss_import(&mut self, tx: &mut Tx) {
        self.cancel_import();
        tx.focus("import", true);
    }

    fn import(&mut self, tx: &mut Tx) {
        let report = match postman::read(&self.import_text.text, MAX_DRAFTS - self.drafts.len()) {
            Ok(report) => report,
            Err(error) => {
                self.import_status = error;
                return;
            }
        };
        let first = self.drafts.len();
        let imported = report.requests.len();
        for (method, url) in report.requests {
            let mut draft = Draft::new(self.next_id);
            draft.method = method;
            draft.url = TextEdit::new(url);
            self.next_id += 1;
            self.drafts.push(draft);
        }
        self.cancel_import();
        self.select(first);
        tx.focus_when_shown("url", true);
        self.notice = format!(
            "Imported {imported} request(s). Skipped {}.",
            report.skipped
        );
    }
}

fn shortcut(state: &mut State, event: &KeyEvent, tx: &mut Tx) -> bool {
    if tx.key_repeat() || state.menu.is_some() {
        return false;
    }
    if state.import_open {
        if event.key == Key::Escape {
            state.dismiss_import(tx);
            return true;
        }
        return false;
    }
    if event.is_command('s') {
        state.save_workspace();
        return true;
    }
    if state.environment_open {
        if event.key == Key::Escape {
            state.close_environments(tx);
            return true;
        }
        return false;
    }
    if state.collections_open && event.key == Key::Escape {
        state.collections_open = false;
        tx.focus_when_shown("collections", true);
        return true;
    }
    if state.response_focused && event.key == Key::Escape {
        state.response_focused = false;
        tx.focus_when_shown("focus-response", true);
        return true;
    }
    if event.is_command('n') {
        state.new_draft(tx);
        return true;
    }
    if event.mods.primary() && event.key == Key::Enter {
        state.send();
        return true;
    }
    false
}

fn main() {
    if rune::set_app_icon(include_bytes!("../assets/relay-icon.png")).is_err() {
        eprintln!("Unable to load the Relay window icon.");
    }
    rune::run(AppSpec {
        min_size: Some((640.0, 490.0)),
        setup: Some(|state: &mut State, waker| {
            state.job.set_waker(waker);
        }),
        poll: Some(|state: &mut State, _, _| state.poll()),
        on_key: Some(shortcut),
        ..AppSpec::new(
            "Relay Desktop",
            (1260.0, 820.0),
            || State::open_workspace(WorkspaceStore::for_current_user()),
            workspace::view,
        )
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use rune::{Env, Runtime};

    fn click(runtime: &mut Runtime<State>, key: &str) {
        let (x, y) = runtime.find(key).expect("control is visible");
        runtime.pointer_down(x, y);
        runtime.pointer_up(x, y);
        runtime.frame(0.0);
    }

    fn press(runtime: &mut Runtime<State>, key: Key) {
        runtime.key(KeyEvent {
            key,
            mods: Default::default(),
        });
        runtime.frame(0.0);
    }

    fn assert_focus(runtime: &Runtime<State>, key: &str) {
        let focused = runtime.elements().into_iter().find(|node| node.focused);
        assert_eq!(focused.and_then(|node| node.key).as_deref(), Some(key));
    }

    #[test]
    fn collection_cards_reopen_drafts_without_execution() {
        let mut state = State::default();
        state.drafts.push(Draft::new(2));
        let mut runtime =
            Runtime::new(state, workspace::view, (640.0, 490.0), Env::new(false, 1.0));
        runtime.frame(0.0);
        click(&mut runtime, "collections");
        assert!(runtime.find("url").is_none());
        runtime.state.send();
        assert!(runtime.state.draft().outcome.is_empty());
        runtime.frame(0.25);
        click(&mut runtime, "card-2");
        assert_eq!(runtime.state.selected, 1);
        assert!(runtime.state.active.is_none());
        assert_focus(&runtime, "request-name");
        click(&mut runtime, "collections");
        press(&mut runtime, Key::Escape);
        assert!(!runtime.state.collections_open);
        assert_focus(&runtime, "collections");
    }

    #[test]
    fn request_tabs_and_import_render_at_minimum_window_size() {
        let env = Env {
            system_dark: true,
            scale: 2.0,
        };
        let mut runtime = Runtime::new(State::default(), workspace::view, (640.0, 490.0), env);
        runtime.frame(0.0);
        for key in ["url", "request-action", "response", "import", "edit-Auth"] {
            assert!(runtime.find(key).is_some(), "missing {key}");
        }
        for (key, expected_count) in [("new", 2), ("import", 2)] {
            let (x, y) = runtime.find(key).unwrap();
            runtime.pointer_down(x, y);
            runtime.pointer_up(x, y);
            runtime.frame(0.0);
            assert_eq!(runtime.state.drafts.len(), expected_count);
        }
        assert!(runtime.state.import_open);
        assert!(runtime.find("import-submit").is_some());
        assert!(runtime.find("request-action").is_none());
    }

    #[test]
    fn ctrl_enter_reaches_send_from_the_focused_url_editor() {
        let mut state = State::default();
        state.draft_mut().auth = "Bearer".into();
        let mut runtime = Runtime::new(state, workspace::view, (900.0, 640.0), Env::new(true, 1.0));
        runtime.frame(0.0);
        let (x, y) = runtime.find("url").unwrap();
        runtime.pointer_down(x, y);
        runtime.pointer_up(x, y);
        runtime.frame(0.0);
        runtime.key(KeyEvent {
            key: Key::Enter,
            mods: rune::Mods {
                cmd: true,
                ctrl: true,
                ..Default::default()
            },
        });
        runtime.frame(0.0);
        assert_eq!(
            runtime.state.draft().outcome,
            "Fill in the authentication fields before sending."
        );
    }

    #[test]
    fn requests_use_a_single_tab_stop_and_arrow_keys_open_the_selected_draft() {
        let mut state = State::default();
        state.drafts.extend((2..=12).map(Draft::new));
        let mut runtime = Runtime::new(state, workspace::view, (640.0, 490.0), Env::new(true, 1.0));
        runtime.frame(0.0);
        click(&mut runtime, "request-1");
        press(&mut runtime, Key::Down);
        assert_focus(&runtime, "request-2");
        assert_eq!(runtime.state.draft().id, 2);
        press(&mut runtime, Key::End);
        assert_focus(&runtime, "request-12");
        assert_eq!(runtime.state.draft().id, 12);
        press(&mut runtime, Key::Home);
        assert_focus(&runtime, "request-1");
        press(&mut runtime, Key::Tab);
        assert_focus(&runtime, "request-name");
    }

    #[test]
    fn import_escape_and_close_restore_focus_to_visible_controls() {
        let mut runtime = Runtime::new(
            State::default(),
            workspace::view,
            (640.0, 490.0),
            Env::new(true, 1.0),
        );
        runtime.frame(0.0);
        click(&mut runtime, "import");
        assert_focus(&runtime, "Postman collection");
        runtime.state.import_text.text = "temporary input".into();
        press(&mut runtime, Key::Escape);
        assert!(!runtime.state.import_open);
        assert!(runtime.state.import_text.text.is_empty());
        assert_focus(&runtime, "import");
        press(&mut runtime, Key::Tab);
        assert_focus(&runtime, "collections");
        press(&mut runtime, Key::Tab);
        assert_focus(&runtime, "request-1");
        click(&mut runtime, "new");
        assert_focus(&runtime, "url");
        for _ in 0..2 {
            runtime.key(KeyEvent {
                key: Key::Tab,
                mods: rune::Mods {
                    shift: true,
                    ..Default::default()
                },
            });
            runtime.frame(0.0);
        }
        assert_focus(&runtime, "close");
        press(&mut runtime, Key::Enter);
        assert_eq!(runtime.state.drafts.len(), 1);
        assert_focus(&runtime, "request-1");
    }

    #[test]
    fn keyboard_opens_selects_and_dismisses_method_and_theme_menus() {
        let mut runtime = Runtime::new(
            State::default(),
            workspace::view,
            (640.0, 490.0),
            Env::new(true, 1.0),
        );
        runtime.frame(0.0);
        press(&mut runtime, Key::Tab);
        assert_focus(&runtime, "theme-trigger");
        press(&mut runtime, Key::Enter);
        assert_eq!(runtime.state.menu, Some("theme"));
        press(&mut runtime, Key::Escape);
        assert_eq!(runtime.state.menu, None);
        assert_focus(&runtime, "theme-trigger");
        for _ in 0..6 {
            press(&mut runtime, Key::Tab);
        }
        assert_focus(&runtime, "method-trigger");
        press(&mut runtime, Key::Enter);
        assert_eq!(runtime.state.menu, Some("method"));
        press(&mut runtime, Key::Down);
        press(&mut runtime, Key::Enter);
        assert_eq!(runtime.state.draft().method, "POST");
        assert_eq!(runtime.state.menu, None);
        assert_focus(&runtime, "method-trigger");
    }

    #[test]
    fn close_request_button_is_clickable_after_a_new_request() {
        let mut runtime = Runtime::new(
            State::default(),
            workspace::view,
            (640.0, 490.0),
            Env::new(true, 1.0),
        );
        runtime.frame(0.0);
        click(&mut runtime, "new");
        runtime.frame(0.25);
        click(&mut runtime, "close");
        assert_eq!(runtime.state.drafts.len(), 1);
        assert_focus(&runtime, "request-1");
    }

    #[test]
    fn keyboard_response_views_and_scrolling_work_in_every_theme_at_minimum_size() {
        for &theme in THEMES {
            for scale in [1.0, 1.25, 1.5, 2.0] {
                let mut state = State {
                    theme: theme.to_owned(),
                    ..State::default()
                };
                state.draft_mut().response = Some(Response {
                    status: 200,
                    reason: "OK",
                    elapsed_ms: 5,
                    bytes: 800,
                    truncated: false,
                    headers: "content-type: text/plain".into(),
                    content_type: "text/plain".into(),
                    body: "Sample response\n".repeat(50),
                    pretty_body: None,
                });
                let mut runtime = Runtime::new(
                    state,
                    workspace::view,
                    (640.0, 490.0),
                    Env::new(theme != "Cobalt Glass", scale),
                );
                runtime.frame(0.0);
                click(&mut runtime, "edit-Parameters");
                press(&mut runtime, Key::End);
                assert_focus(&runtime, "edit-Organize");
                assert_eq!(runtime.state.editor, "Organize");
                press(&mut runtime, Key::Left);
                assert_focus(&runtime, "edit-Preview");
                press(&mut runtime, Key::Left);
                assert_focus(&runtime, "edit-Auth");
                assert_eq!(runtime.state.editor, "Auth");
                click(&mut runtime, "view-body");
                press(&mut runtime, Key::Right);
                assert_focus(&runtime, "view-raw");
                assert!(runtime.state.response_view == ResponseView::Raw);
                press(&mut runtime, Key::End);
                assert_focus(&runtime, "view-headers");
                assert!(runtime.state.response_view == ResponseView::Headers);
                press(&mut runtime, Key::Home);
                assert_focus(&runtime, "view-body");
                press(&mut runtime, Key::Tab);
                assert_focus(&runtime, "copy");
                press(&mut runtime, Key::Tab);
                assert_focus(&runtime, "response-body");
                assert_eq!(runtime.scroll_at_bottom("response-body"), Some(false));
                press(&mut runtime, Key::End);
                assert_eq!(runtime.scroll_at_bottom("response-body"), Some(true));
                press(&mut runtime, Key::Home);
                assert_eq!(runtime.scroll_at_bottom("response-body"), Some(false));
            }
        }
    }

    #[test]
    fn auth_indicator_follows_the_draft_and_keeps_credentials_out_of_ui_metadata() {
        let mut state = State::default();
        state.draft_mut().auth = "Bearer".into();
        state.draft_mut().secret = TextEdit::new("fixture-user").secure();
        let mut admin = Draft::new(2);
        admin.auth = "Bearer".into();
        admin.secret = TextEdit::new("fixture-admin").secure();
        state.drafts.extend([admin, Draft::new(3)]);
        let mut runtime = Runtime::new(state, workspace::view, (640.0, 490.0), Env::new(true, 1.0));
        runtime.frame(0.0);
        for (id, credential) in [(1, "fixture-user"), (2, "fixture-admin")] {
            click(&mut runtime, &format!("request-{id}"));
            assert!(runtime.elements().iter().any(|element| {
                element.key.as_deref() == Some("edit-Auth")
                    && element.label.as_deref() == Some("Auth · Bearer")
            }));
            click(&mut runtime, "edit-Auth");
            let secret = runtime
                .elements()
                .into_iter()
                .find(|element| element.key.as_deref() == Some("secret"))
                .unwrap();
            assert!(secret.text.is_none());
            assert!(matches!(
                runtime.state.draft().request().unwrap().auth,
                Auth::Bearer(value) if value == credential
            ));
        }
        click(&mut runtime, "request-3");
        assert!(matches!(
            runtime.state.draft().request().unwrap().auth,
            Auth::None
        ));
        assert!(runtime.elements().iter().any(|element| {
            element.key.as_deref() == Some("edit-Auth") && element.label.as_deref() == Some("Auth")
        }));
    }

    #[test]
    fn resolves_the_selected_collection_and_blocks_a_moved_draft() {
        let mut state = State::default();
        let draft = state.draft_mut();
        draft.collection = TextEdit::new("Catalog");
        draft.method = "POST".into();
        draft.url = TextEdit::new("{{base}}/items?tag=original");
        draft.query.push(Pair::new("tag", "{{site}}"));
        draft.headers.push(Pair::new("X-Shop", "{{site}}"));
        draft.body = TextEdit::new(r#"{"shop":"{{site}}"}"#);
        state.choose_environment("Local");
        state.environments = vec![Environment {
            selection: state.draft().environment.clone().unwrap(),
            variables: vec![
                Variable {
                    name: TextEdit::new("base"),
                    value: TextEdit::new("http://127.0.0.1:8000"),
                    private: false,
                },
                Variable {
                    name: TextEdit::new("site"),
                    value: TextEdit::new("New York"),
                    private: false,
                },
            ],
        }];
        let (request, private_url) = state.prepare().unwrap();
        assert!(!private_url);
        assert_eq!(
            transport::request_url(&request.url, &request.query)
                .unwrap()
                .as_str(),
            "http://127.0.0.1:8000/items?tag=original&tag=New+York"
        );
        assert_eq!(request.headers[1].1, "New York");
        assert_eq!(request.body, r#"{"shop":"New York"}"#);
        state.environments[0].variables[1].private = true;
        assert!(state.prepare().unwrap().1);
        state.draft_mut().collection = TextEdit::new("Other");
        let mut other = state.environments[0].selection.clone();
        other.collection = "Other".into();
        state.environments.push(Environment {
            selection: other,
            variables: Vec::new(),
        });
        state.send();
        assert!(state.active.is_none());
        assert!(state.draft().outcome.contains("this collection"));
        state.choose_environment("Local");
        state.send();
        assert!(state.active.is_none());
        assert!(state.draft().outcome.contains("Variable base is missing"));
    }

    #[test]
    fn environment_editor_and_redacted_preview_at_minimum_window_size() {
        let mut state = State::default();
        state.draft_mut().collection = TextEdit::new("Catalog");
        state.draft_mut().url = TextEdit::new("https://example.invalid/{{private}}");
        let mut runtime = Runtime::new(state, workspace::view, (640.0, 490.0), Env::new(true, 2.0));
        runtime.frame(0.0);
        click(&mut runtime, "edit-Organize");
        runtime.frame(0.25);
        click(&mut runtime, "manage-environments");
        assert!(runtime.state.environment_open);
        runtime.frame(0.0);
        assert_focus(&runtime, "new-environment-name");
        runtime.state.environment_name = TextEdit::new("Staging");
        runtime.frame(0.25);
        click(&mut runtime, "create-environment");
        assert_focus(&runtime, "variable-name-0");
        runtime.state.environments[0].variables[0].name = TextEdit::new("private");
        runtime.state.environments[0].variables[0].value =
            TextEdit::new("private-fixture-value").secure();
        runtime.frame(0.0);
        let metadata = runtime.elements();
        assert!(metadata.iter().all(|node| {
            !node
                .text
                .as_deref()
                .is_some_and(|s| s.contains("private-fixture-value"))
        }));
        press(&mut runtime, Key::Escape);
        assert_focus(&runtime, "manage-environments");
        click(&mut runtime, "edit-Preview");
        let metadata = runtime.elements();
        assert!(metadata.iter().any(|node| {
            node.text
                .as_deref()
                .is_some_and(|s| s.contains("URL hidden"))
        }));
        assert!(metadata.iter().all(|node| {
            !node
                .text
                .as_deref()
                .is_some_and(|s| s.contains("private-fixture-value"))
        }));
        assert!(runtime.find("request-action").is_some());
        assert!(runtime.find("response").is_some());
    }

    #[test]
    fn recent_result_opens_its_draft_without_sending_again() {
        let mut state = State::default();
        state.drafts.push(Draft::new(2));
        state.history.push(RecentResult {
            draft_id: 2,
            title: "Invoices".into(),
            method: "GET".into(),
            status: 200,
            elapsed_ms: 8,
        });
        let mut runtime = Runtime::new(state, workspace::view, (640.0, 490.0), Env::default());
        runtime.frame(0.0);
        click(&mut runtime, "recent-0");
        assert_eq!(runtime.state.draft().id, 2);
        assert!(runtime.state.active.is_none());
        assert_focus(&runtime, "request-name");
    }

    #[test]
    fn expanding_response_and_escape_preserve_the_editor_draft() {
        let mut runtime = Runtime::new(
            State::default(),
            workspace::view,
            (640.0, 490.0),
            Env::default(),
        );
        runtime.frame(0.0);
        click(&mut runtime, "url");
        runtime.paste("https://example.test/items");
        click(&mut runtime, "focus-response");
        assert!(runtime.find("url").is_none());
        press(&mut runtime, Key::Escape);
        assert!(runtime.find("url").is_some());
        assert_eq!(runtime.state.draft().url.text, "https://example.test/items");
        assert_focus(&runtime, "focus-response");
    }

    #[test]
    fn keyboard_focus_stays_on_the_request_action_during_cancellation() {
        let server = std::net::TcpListener::bind(("127.0.0.1", 0)).unwrap();
        let mut state = State::default();
        state.draft_mut().url = TextEdit::new(format!("http://{}", server.local_addr().unwrap()));
        state.drafts.push(Draft::new(2));
        let mut runtime = Runtime::new(state, workspace::view, (640.0, 490.0), Env::new(true, 1.0));
        runtime.frame(0.0);
        click(&mut runtime, "url");
        press(&mut runtime, Key::Tab);
        assert_focus(&runtime, "request-action");
        press(&mut runtime, Key::Enter);
        assert!(runtime.state.active.is_some());
        assert_focus(&runtime, "request-action");
        click(&mut runtime, "request-2");
        assert_eq!(runtime.state.draft().id, 2);
        let action = runtime
            .elements()
            .into_iter()
            .find(|element| element.key.as_deref() == Some("request-action"))
            .unwrap();
        assert_eq!(action.label.as_deref(), Some("View active request"));
        click(&mut runtime, "url");
        press(&mut runtime, Key::Tab);
        press(&mut runtime, Key::Enter);
        assert_eq!(runtime.state.draft().id, 1);
        assert!(runtime.state.active.is_some());
        assert_focus(&runtime, "request-action");
        press(&mut runtime, Key::Enter);
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
        while !runtime.state.poll() {
            assert!(
                std::time::Instant::now() < deadline,
                "request stopped responding"
            );
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        runtime.frame(0.0);
        assert!(runtime.state.active.is_none());
        assert!(
            runtime
                .state
                .draft()
                .outcome
                .to_lowercase()
                .contains("cancel")
        );
        assert_focus(&runtime, "request-action");
    }
}
