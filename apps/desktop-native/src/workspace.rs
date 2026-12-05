use std::collections::BTreeMap;

use rune::color::hex;
use rune::{
    Color, Curve, Cx, Easing, El, Icon, ScrollSpec, Span, TextEdit, TextStyle, Transition, col, el,
    icon, row, text, text_input,
};
use rune_kit::{Kit, PaletteFocus, PaletteSeed, Select, SelectAppearance};

use crate::{
    AUTH, EDITORS, Pair, ResponseView, State, THEMES,
    auth_profiles::TAB_AUTH,
    environments::{MAX_VARIABLES, NONE, Variable},
    transport::{self, METHODS},
};

const LABEL: TextStyle = TextStyle::new(12.0, 550.0);
const SMALL: TextStyle = TextStyle::new(11.0, 500.0);
const TITLE: TextStyle = TextStyle::new(16.0, 675.0);
const CODE: TextStyle = TextStyle::new(13.0, 430.0).mono();
const SCROLL: ScrollSpec = ScrollSpec {
    stick_bottom: false,
};

static RELAY: Icon = Icon {
    name: "relay-symbol",
    view: 40.0,
    body: include_str!("../../web/public/brand/relay-symbol.svg"),
};
static PLUS: Icon = Icon {
    name: "add",
    view: 16.0,
    body: r#"<path d="M8 3v10M3 8h10" fill="none" stroke="currentColor" stroke-width="1.4" stroke-linecap="round"/>"#,
};
static IMPORT: Icon = Icon {
    name: "import",
    view: 16.0,
    body: r#"<path d="M8 2v8m-3-3 3 3 3-3M3 10v3h10v-3" fill="none" stroke="currentColor" stroke-width="1.4" stroke-linecap="round" stroke-linejoin="round"/>"#,
};
static SEND: Icon = Icon {
    name: "send",
    view: 16.0,
    body: r#"<path d="M2.5 8h10M8 3.5 12.5 8 8 12.5" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"/>"#,
};
static CLOSE: Icon = Icon {
    name: "close",
    view: 16.0,
    body: r#"<path d="m4 4 8 8m0-8-8 8" fill="none" stroke="currentColor" stroke-width="1.4" stroke-linecap="round"/>"#,
};
static EXCHANGE: Icon = Icon {
    name: "http-exchange",
    view: 48.0,
    body: r#"<g fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round"><path d="M6 16h9c5 0 5 8 10 8h15m-5-5 5 5-5 5"/><path opacity=".5" d="M42 33h-9c-5 0-5-8-10-8H8m5-5-5 5 5 5"/></g>"#,
};

fn response_arrival(element: El) -> El {
    element
        .transition(Transition::offset(0.0, 3.0).combined(Transition::opacity()))
        .transition_motion(
            Curve::tween(0.16, Easing::EASE_OUT),
            Curve::tween(0.08, Easing::EASE_IN),
        )
}

struct Palette {
    canvas: Color,
    rail: Color,
    panel: Color,
    input: Color,
    edge: Color,
    text: Color,
    muted: Color,
    accent: Color,
    ink: Color,
    danger: Color,
    amber: Color,
    green: Color,
    light: bool,
}

fn color(value: &str) -> Color {
    hex(value).expect("valid theme color")
}

fn palette(theme: &str) -> Palette {
    let colors = match theme {
        "Midnight Glass" => [
            "#16151f", "#2b283a", "#201f2c", "#242230", "#413e52", "#f0eef8", "#b4afc5", "#b4a6ff",
            "#211c32",
        ],
        "One Dark" => [
            "#21242c", "#1b1e25", "#272b34", "#1e2128", "#383e4a", "#edf0f7", "#a9b1c3", "#79c1ff",
            "#111d28",
        ],
        "Gruvbox" => [
            "#282522", "#211e1c", "#302c27", "#23201d", "#484038", "#f7e7cb", "#c8b398", "#eac171",
            "#241b10",
        ],
        "Nord" => [
            "#272d3a", "#202531", "#303746", "#232a36", "#434e62", "#edf3fc", "#b9c5d9", "#96c9e2",
            "#15242d",
        ],
        "Cobalt Glass" => [
            "#faf9fc", "#edeaf5", "#ffffff", "#fbfafc", "#e1dfe8", "#272432", "#625e70", "#5342be",
            "#ffffff",
        ],
        _ => [
            "#161e22", "#11181c", "#1a2529", "#11191d", "#344248", "#eaf2f1", "#a5b6b9", "#8ce1bf",
            "#132820",
        ],
    };
    let [canvas, rail, panel, input, edge, text, muted, accent, ink] = colors.map(color);
    let light = theme == "Cobalt Glass";
    Palette {
        canvas,
        rail,
        panel,
        input,
        edge,
        text,
        muted,
        accent,
        ink,
        light,
        danger: color(if light { "#98383d" } else { "#ff9da3" }),
        amber: color(if light { "#855a24" } else { "#edc37b" }),
        green: color(if light { "#226d49" } else { "#8bd7ab" }),
    }
}

fn method_color(method: &str, p: &Palette) -> Color {
    match method {
        "GET" => p.green,
        "POST" => p.amber,
        "DELETE" => p.danger,
        "PUT" | "PATCH" => color(if p.light { "#2f62a7" } else { "#c3b3fa" }),
        _ => p.muted,
    }
}

fn status_color(status: u16, p: &Palette) -> Color {
    match status {
        200..=299 => p.green,
        300..=399 => p.amber,
        400.. => p.danger,
        _ => p.muted,
    }
}

fn caption(value: impl Into<String>, p: &Palette) -> El {
    text(value.into()).font(SMALL).color(p.muted)
}

fn button(key: &str, label: &str, glyph: Option<&'static Icon>, primary: bool, p: &Palette) -> El {
    let (bg, ink, hover) = if primary {
        (
            if p.light { p.text } else { p.accent },
            p.ink,
            p.accent.mix(p.text, 0.22),
        )
    } else {
        (p.panel, p.text, p.panel.mix(p.text, 0.08))
    };
    let mut content = row().items_center().gap(7.0);
    if let Some(glyph) = glyph {
        content = content.child(icon(glyph, 14.0).color(ink));
    }
    content = content.child(text(label).font(LABEL).color(ink));
    el().key(key)
        .role("button")
        .label(label)
        .focusable(true)
        .press_on_return()
        .h(34.0)
        .px(11.0)
        .center()
        .radius(10.0)
        .fill(bg)
        .press_scale(if primary { 0.965 } else { 0.982 })
        .press_motion(
            Curve::tween(0.07, Easing::EASE_OUT),
            Curve::tween(0.13, Easing::EASE_OUT),
        )
        .press_fill(bg.mix(ink, 0.14))
        .hover_fill(hover)
        .focus_ring(2.0, 1.0, p.accent)
        .child(content)
}

fn close_button(key: String, label: &str, p: &Palette) -> El {
    el().key(key)
        .role("button")
        .label(label)
        .focusable(true)
        .press_on_return()
        .size(28.0, 28.0)
        .center()
        .radius(5.0)
        .hover_fill(p.panel.mix(p.text, 0.09))
        .focus_ring(2.0, 0.0, p.accent)
        .child(icon(&CLOSE, 14.0).color(p.muted))
}

fn tab(key: String, label: &str, selected: bool, p: &Palette) -> El {
    el().key(key)
        .role("tab")
        .label(label)
        .focus_selected(selected)
        .focusable(true)
        .press_on_return()
        .h(29.0)
        .px(10.0)
        .center()
        .radius(15.0)
        .fill(if selected { p.text } else { Color::TRANSPARENT })
        .hover_fill(if selected { p.text } else { p.rail })
        .focus_ring(2.0, -2.0, p.accent)
        .child(
            text(label)
                .font(LABEL)
                .color(if selected { p.panel } else { p.muted }),
        )
}

fn field(key: impl Into<String>, value: &TextEdit, label: &str, hint: &str, p: &Palette) -> El {
    text_input(value, CODE)
        .key(key)
        .label(label)
        .single_line()
        .placeholder(hint, p.muted)
        .color(p.text)
        .grow(1.0)
        .shrink()
        .min_w(0.0)
        .h(33.0)
        .px(9.0)
        .py(7.0)
        .fill(p.input)
        .radius(4.0)
        .focus_ring(2.0, -1.0, p.accent)
}

fn editor_text(key: &'static str, value: &TextEdit, hint: &str, height: f32, p: &Palette) -> El {
    text_input(value, CODE)
        .key(key)
        .label(key)
        .placeholder(hint, p.muted)
        .color(p.text)
        .w_full()
        .h(height)
        .padding(10.0)
        .fill(p.input)
        .border(1.0, p.edge)
        .radius(6.0)
        .focus_ring(2.0, 0.0, p.accent)
}

fn select(
    key: &'static str,
    label: &str,
    values: &[&str],
    value: &str,
    width: f32,
    state: &State,
) -> Select {
    Select::new(key, values)
        .label(label)
        .appearance(SelectAppearance::Field)
        .width(width)
        .current(Some(value))
        .open(state.menu == Some(key))
        .on_toggle(move |state: &mut State| state.menu = (state.menu != Some(key)).then_some(key))
        .on_close(|state: &mut State| state.menu = None)
}

fn pair_table(state: &State, headers: bool, p: &Palette) -> El {
    let d = state.draft();
    let entries = if headers { &d.headers } else { &d.query };
    let kind = if headers { "header" } else { "parameter" };
    fn rows(state: &mut State, headers: bool) -> &mut Vec<Pair> {
        let draft = state.draft_mut();
        if headers {
            &mut draft.headers
        } else {
            &mut draft.query
        }
    }
    let items = entries.iter().enumerate().map(|(i, entry)| {
        let name_key = format!("{kind}-name-{i}");
        let value_key = format!("{kind}-value-{i}");
        row()
            .key(format!("{kind}-row-{i}"))
            .w_full()
            .items_center()
            .gap(8.0)
            .child(
                field(
                    name_key,
                    &entry.name,
                    &format!("{kind} {} name", i + 1),
                    "Name",
                    p,
                )
                .on_edit(move |s: &mut State| &mut rows(s, headers)[i].name),
            )
            .child(
                field(
                    value_key,
                    &entry.value,
                    &format!("{kind} {} value", i + 1),
                    "Value",
                    p,
                )
                .on_edit(move |s: &mut State| &mut rows(s, headers)[i].value),
            )
            .child(
                close_button(
                    format!("remove-{kind}-{i}"),
                    &format!("Remove {kind} {}", i + 1),
                    p,
                )
                .on_press_tx(move |s: &mut State, tx| {
                    let entries = rows(s, headers);
                    entries.remove(i);
                    if entries.is_empty() {
                        entries.push(Pair::new("", ""));
                    }
                    tx.focus(format!("{kind}-name-{}", i.min(entries.len() - 1)), true);
                }),
            )
    });
    let add = if entries.len() < 100 {
        button("add-pair", "Add row", Some(&PLUS), false, p).on_press_tx(
            move |s: &mut State, tx| {
                let entries = rows(s, headers);
                let i = entries.len();
                if i < 100 {
                    entries.push(Pair::new("", ""));
                    let key = format!("{kind}-name-{i}");
                    tx.scroll_into_view(key.clone());
                    tx.focus_when_shown(key, true);
                }
            },
        )
    } else {
        caption("100 rows", p)
    };
    col()
        .w_full()
        .padding(7.0)
        .gap(4.0)
        .child(
            row()
                .items_center()
                .justify_between()
                .px(4.0)
                .child(caption(
                    if headers {
                        "Request headers"
                    } else {
                        "URL query parameters"
                    },
                    p,
                ))
                .child(add),
        )
        .child(
            col()
                .key("request-pairs")
                .w_full()
                .gap(4.0)
                .max_h(74.0)
                .shrink()
                .scroll(SCROLL)
                .children(items),
        )
}

fn auth(state: &State, p: &Palette, kit: &Kit, layers: &mut Vec<El>) -> El {
    let d = state.draft();
    let options = std::iter::once(TAB_AUTH)
        .chain(state.profiles.iter().map(|profile| profile.name.as_str()))
        .collect::<Vec<_>>();
    let selector = select(
        "auth-profile",
        "Request auth profile",
        &options,
        d.profile.as_deref().unwrap_or(TAB_AUTH),
        162.0,
        state,
    )
    .on_choose(|s: &mut State, name, _| s.choose_profile(name))
    .build(kit, layers)
    .press_on_return();
    let panel = col().w_full().padding(9.0).gap(6.0);
    let top = row().items_center().gap(7.0).child(selector);
    let status = if state.profile_status.is_empty() {
        state.profile_storage_error.unwrap_or("")
    } else {
        &state.profile_status
    };
    let panel = if let Some(profile) = state.profile() {
        let source = if profile.remembered {
            "Remembered"
        } else {
            "Session only"
        };
        let remember = if profile.remembered {
            "Forget from device"
        } else {
            "Remember profile"
        };
        panel
            .child(top.child(caption(format!("{} · {source}", profile.auth.label()), p)))
            .child(caption(profile.origin.as_str(), p).truncate())
            .child(
                row()
                    .items_center()
                    .gap(7.0)
                    .child(
                        button("remember-profile", remember, None, false, p)
                            .on_press(State::remember_profile),
                    )
                    .child(
                        button("remove-profile", "Remove profile", None, false, p)
                            .on_press_tx(State::remove_profile),
                    ),
            )
    } else {
        panel
            .child(top.child(caption("This tab’s credentials stay in this session.", p)))
            .child(inline_auth(state, p, kit, layers))
    };
    if status.is_empty() {
        panel
    } else {
        panel.child(text(status).font(SMALL).color(p.danger).wrap())
    }
}

fn inline_auth(state: &State, p: &Palette, kit: &Kit, layers: &mut Vec<El>) -> El {
    let d = state.draft();
    let select = select("auth", "Authentication", AUTH, &d.auth, 105.0, state)
        .on_choose(|s: &mut State, value, _| {
            s.menu = None;
            let draft = s.draft_mut();
            if draft.auth != value {
                draft.auth = value.into();
                draft.identity = TextEdit::new("");
                draft.secret = TextEdit::new("").secure();
            }
        })
        .build(kit, layers)
        .press_on_return();
    let mut controls = row().items_center().gap(7.0).child(select);
    if matches!(d.auth.as_str(), "Basic" | "API key") {
        let label = if d.auth == "Basic" {
            "Username"
        } else {
            "Header name"
        };
        controls = controls.child(
            field("identity", &d.identity, label, label, p)
                .on_edit(|s: &mut State| &mut s.draft_mut().identity),
        );
    }
    if d.auth != "None" {
        controls = controls.child(
            field(
                "secret",
                &d.secret,
                "Credential value",
                "Credential value",
                p,
            )
            .secure()
            .on_edit(|s: &mut State| &mut s.draft_mut().secret),
        );
        return col().w_full().gap(6.0).child(controls).child(
            row()
                .w_full()
                .items_center()
                .gap(7.0)
                .child(
                    field(
                        "profile-name",
                        &state.profile_name,
                        "New auth profile name",
                        "Profile name",
                        p,
                    )
                    .on_edit(|s: &mut State| &mut s.profile_name),
                )
                .child(
                    button("add-auth-profile", "Create profile", None, false, p)
                        .on_press_tx(State::add_profile),
                ),
        );
    }
    controls
}

fn environment_select(state: &State, kit: &Kit, layers: &mut Vec<El>) -> El {
    let draft = state.draft();
    let collection = draft.collection.text.trim();
    let options = std::iter::once(NONE)
        .chain(
            state
                .environments
                .iter()
                .filter(|env| env.selection.collection == collection)
                .map(|env| env.selection.name.as_str()),
        )
        .collect::<Vec<_>>();
    let current = if let Some(index) = state.environment_index() {
        state.environments[index].selection.name.as_str()
    } else if draft.environment.is_some() {
        "Choose environment"
    } else {
        NONE
    };
    select(
        "environment",
        "Request environment",
        &options,
        current,
        154.0,
        state,
    )
    .on_choose(|s: &mut State, name, _| s.choose_environment(name))
    .build(kit, layers)
    .press_on_return()
}

fn organize(state: &State, p: &Palette) -> El {
    let draft = state.draft();
    let names = row()
        .w_full()
        .gap(8.0)
        .child(
            field(
                "collection-name",
                &draft.collection,
                "Collection name",
                "Collection name",
                p,
            )
            .on_edit(|s: &mut State| &mut s.draft_mut().collection),
        )
        .child(
            field(
                "folder-name",
                &draft.folder,
                "Folder name",
                "Folder name (optional)",
                p,
            )
            .on_edit(|s: &mut State| &mut s.draft_mut().folder),
        );
    let group = col().w_full().padding(10.0).gap(7.0).child(names);
    if draft.collection.text.trim().is_empty() {
        group.child(caption("Name a collection to use environments.", p).wrap())
    } else {
        group.child(
            row().gap(8.0).items_center().child(
                button("manage-environments", "Manage environments", None, false, p)
                    .on_press_tx(State::open_environments),
            ),
        )
    }
}

fn environments_view(state: &State, p: &Palette, kit: &Kit, layers: &mut Vec<El>) -> El {
    let mut editor = col()
        .w_full()
        .gap(9.0)
        .child(
            row()
                .items_center()
                .justify_between()
                .gap(8.0)
                .child(text("Environments").font(TITLE).color(p.text))
                .child(
                    button("close-environments", "Back to request", None, false, p)
                        .on_press_tx(State::close_environments),
                ),
        )
        .child(
            caption(
                format!("Collection: {}", state.draft().collection.text.trim()),
                p,
            )
            .truncate(),
        )
        .child(
            row()
                .w_full()
                .gap(8.0)
                .items_center()
                .child(
                    field(
                        "new-environment-name",
                        &state.environment_name,
                        "New environment name",
                        "New environment name",
                        p,
                    )
                    .on_edit(|s: &mut State| &mut s.environment_name),
                )
                .child(
                    button("create-environment", "Create", Some(&PLUS), true, p)
                        .on_press_tx(State::create_environment),
                ),
        )
        .child(
            row()
                .items_center()
                .gap(8.0)
                .child(environment_select(state, kit, layers)),
        );
    if !state.environment_status.is_empty() {
        editor = editor.child(
            text(&state.environment_status)
                .font(LABEL)
                .color(p.danger)
                .wrap(),
        );
    }
    let Some(index) = state.environment_index() else {
        return editor.child(caption("Select an environment to edit its variables.", p).wrap());
    };
    if state.confirm_environment_removal {
        editor = editor
            .child(caption(
                "Remove this environment and clear it from its requests?",
                p,
            ))
            .child(
                row()
                    .gap(8.0)
                    .child(
                        button(
                            "confirm-remove-environment",
                            "Confirm removal",
                            None,
                            false,
                            p,
                        )
                        .on_press_tx(State::remove_environment),
                    )
                    .child(
                        button("cancel-remove-environment", "Cancel", None, false, p).on_press_tx(
                            |s: &mut State, tx| {
                                s.confirm_environment_removal = false;
                                tx.focus_when_shown("remove-environment", true);
                            },
                        ),
                    ),
            );
        return editor;
    }
    editor = editor.child(
        button("remove-environment", "Remove environment", None, false, p).on_press_tx(
            |s: &mut State, tx| {
                s.confirm_environment_removal = true;
                tx.focus_when_shown("cancel-remove-environment", true);
            },
        ),
    );
    let env = &state.environments[index];
    let variables = env.variables.iter().enumerate().map(|(i, variable)| {
        let value = field(
            format!("variable-value-{i}"),
            &variable.value,
            &format!("Variable {} value", i + 1),
            "Value",
            p,
        );
        let value = if variable.private {
            value.secure()
        } else {
            value
        };
        row()
            .w_full()
            .gap(6.0)
            .items_center()
            .child(
                field(
                    format!("variable-name-{i}"),
                    &variable.name,
                    &format!("Variable {} name", i + 1),
                    "Name",
                    p,
                )
                .on_edit(move |s: &mut State| &mut s.environments[index].variables[i].name),
            )
            .child(
                value.on_edit(move |s: &mut State| &mut s.environments[index].variables[i].value),
            )
            .child(
                button(
                    &format!("variable-privacy-{i}"),
                    if variable.private {
                        "Private"
                    } else {
                        "Public"
                    },
                    None,
                    false,
                    p,
                )
                .label(if variable.private {
                    "Private value. Switch to public and clear value"
                } else {
                    "Public value. Switch to private and clear value"
                })
                .on_press(move |s: &mut State| {
                    let variable = &mut s.environments[index].variables[i];
                    variable.private = !variable.private;
                    variable.value = if variable.private {
                        TextEdit::new("").secure()
                    } else {
                        TextEdit::new("")
                    };
                }),
            )
            .child(
                close_button(
                    format!("remove-variable-{i}"),
                    &format!("Remove variable {}", i + 1),
                    p,
                )
                .on_press_tx(move |s: &mut State, tx| {
                    s.environments[index].variables.remove(i);
                    tx.focus("add-variable", true);
                }),
            )
    });
    editor = editor
        .child(
            caption(
                "Private values stay in this session. Switching privacy clears the value.",
                p,
            )
            .wrap(),
        )
        .child(
            col()
                .key("environment-variables")
                .w_full()
                .gap(5.0)
                .max_h(195.0)
                .shrink()
                .scroll(SCROLL)
                .children(variables),
        );
    if env.variables.len() < MAX_VARIABLES {
        editor = editor.child(
            button("add-variable", "Add variable", Some(&PLUS), false, p).on_press_tx(
                move |s: &mut State, tx| {
                    let rows = &mut s.environments[index].variables;
                    let key = format!("variable-name-{}", rows.len());
                    rows.push(Variable::new());
                    tx.scroll_into_view(key.clone());
                    tx.focus_when_shown(key, true);
                },
            ),
        );
    }
    editor
}

fn request_preview(state: &State, p: &Palette) -> El {
    let result = state.prepare().and_then(|(request, private_url)| {
        let url = transport::request_url(&request.url, &request.query)?;
        let target = if private_url {
            "URL hidden because it contains a private variable".into()
        } else {
            url.to_string()
        };
        Ok((
            format!("{}  {target}", request.method),
            format!(
                "{} header(s) · {} body bytes · Auth: {}",
                request.headers.len(),
                request.body.len(),
                request.auth.label()
            ),
        ))
    });
    let panel = col().w_full().padding(9.0).gap(5.0).key("request-preview");
    match result {
        Ok((target, summary)) => panel
            .child(
                row()
                    .w_full()
                    .key("preview-url-scroll")
                    .scroll(SCROLL)
                    .max_h(60.0)
                    .child(text(target).font(CODE).color(p.text).wrap()),
            )
            .child(caption(summary, p)),
        Err(error) => panel.child(text(error).font(LABEL).color(p.danger).wrap()),
    }
}

fn composer(state: &State, p: &Palette, kit: &Kit, layers: &mut Vec<El>) -> El {
    let d = state.draft();
    let method = select("method", "HTTP method", METHODS, &d.method, 86.0, state)
        .on_choose(|s: &mut State, value, _| {
            s.draft_mut().method = value.into();
            s.menu = None;
        })
        .build(kit, layers)
        .press_on_return();
    let target = field(
        "url",
        &d.url,
        "Request URL",
        "https://api.example.com/v1",
        p,
    )
    .on_edit(|s: &mut State| &mut s.draft_mut().url);
    let send = match state.active_draft_index() {
        Some(index) if index == state.selected => {
            button("request-action", "Cancel", None, false, p).on_press(State::cancel)
        }
        Some(_) => button("request-action", "View active", None, false, p)
            .label("View active request")
            .on_press(State::show_active_draft),
        None => button("request-action", "Send", Some(&SEND), true, p).on_press(State::send),
    }
    .w(108.0);
    let editor = match state.editor {
        "Parameters" => pair_table(state, false, p),
        "Headers" => pair_table(state, true, p),
        "Body" if matches!(d.method.as_str(), "GET" | "HEAD") => col().padding(12.0).child(
            caption("Choose a different method to send a request body.", p),
        ),
        "Body" => col().padding(8.0).child(
            editor_text("Request body", &d.body, "Enter a request body", 82.0, p)
                .on_edit(|s: &mut State| &mut s.draft_mut().body),
        ),
        "Organize" => organize(state, p),
        "Preview" => request_preview(state, p),
        _ => auth(state, p, kit, layers),
    };
    col()
        .w_full()
        .fill(p.panel)
        .radius(12.0)
        .border(1.0, p.edge)
        .child(
            row()
                .items_center()
                .w_full()
                .gap(7.0)
                .padding(7.0)
                .radius(12.0)
                .fill(if p.light { color("#e4e0fa") } else { p.rail })
                .child(method)
                .child(target)
                .child(send),
        )
        .child(
            col()
                .w_full()
                .border_sides([1.0, 0.0, 0.0, 0.0], p.edge)
                .child(
                    row()
                        .role("tablist")
                        .focus_group()
                        .label("Request editor")
                        .padding(5.0)
                        .border_sides([0.0, 0.0, 1.0, 0.0], p.edge)
                        .children(EDITORS.iter().map(|&name| {
                            let label = if name == "Auth" && state.auth_label() != "None" {
                                format!("Auth · {}", state.auth_label())
                            } else {
                                name.to_owned()
                            };
                            tab(format!("edit-{name}"), &label, state.editor == name, p)
                                .on_press(move |s: &mut State| s.editor = name)
                        })),
                )
                .child(editor),
        )
}

fn response(state: &State, p: &Palette, kit: &Kit) -> El {
    let d = state.draft();
    let busy = state.active.as_ref().is_some_and(|(id, _)| *id == d.id);
    let top = row()
        .items_center()
        .justify_between()
        .px(12.0)
        .h(38.0)
        .fill(if p.light { color("#e3f4ed") } else { p.rail })
        .border_sides([0.0, 0.0, 1.0, 0.0], p.edge)
        .child(
            row()
                .items_center()
                .gap(8.0)
                .child(text("Response").font(TITLE).color(p.text))
                .child(
                    button(
                        "focus-response",
                        if state.response_focused {
                            "Show request"
                        } else {
                            "Expand"
                        },
                        None,
                        false,
                        p,
                    )
                    .label(if state.response_focused {
                        "Show request editor"
                    } else {
                        "Expand response pane"
                    })
                    .h(26.0)
                    .on_press_tx(|s: &mut State, tx| {
                        s.response_focused = !s.response_focused;
                        tx.focus_when_shown("focus-response", true);
                    }),
                ),
        );
    let top = if busy {
        top.child(
            el().w(38.0)
                .h(4.0)
                .radius(2.0)
                .fill(p.rail)
                .clip_rounded(2.0)
                .child(
                    el().w(12.0)
                        .h(4.0)
                        .radius(2.0)
                        .fill(p.accent)
                        .looping(rune::LoopSpec::slide(0.85, [-12.0, 0.0], [38.0, 0.0])),
                ),
        )
    } else {
        top
    };
    let (top, content) = if let Some(result) = &d.response {
        let tone = status_color(result.status, p);
        let status = response_arrival(
            row()
                .key(format!("status-{}-{}", d.id, result.status))
                .items_center()
                .gap(10.0)
                .child(
                    el().h(23.0)
                        .px(7.0)
                        .center()
                        .radius(4.0)
                        .fill(p.panel.mix(tone, if p.light { 0.11 } else { 0.07 }))
                        .child(
                            text(format!("{} {}", result.status, result.reason))
                                .font(LABEL)
                                .color(tone),
                        ),
                )
                .child(caption(format!("{} ms", result.elapsed_ms), p))
                .child(caption(format!("{} B", result.bytes), p)),
        );
        let formatted = result
            .pretty_body
            .as_ref()
            .filter(|_| state.response_view == ResponseView::Body);
        let body = match state.response_view {
            ResponseView::Headers => &result.headers,
            ResponseView::Raw => &result.body,
            ResponseView::Body => formatted.map(|json| &json.text).unwrap_or(&result.body),
        };
        let viewing_headers = state.response_view == ResponseView::Headers;
        let end = body.floor_char_boundary(32 * 1024);
        let mut payload = text(if body.is_empty() {
            "No content"
        } else {
            &body[..end]
        })
        .font(CODE)
        .color(p.text)
        .w_full()
        .wrap_anywhere()
        .selectable(true);
        if let Some(json) = formatted {
            let key_color = color(if p.light { "#2e649a" } else { "#a7c7eb" });
            payload = payload.spans(
                json.strings
                    .iter()
                    .map(|value| {
                        Span::new(value.start, value.end).color(if value.is_key {
                            key_color
                        } else {
                            p.green
                        })
                    })
                    .collect::<Vec<_>>(),
            );
        }
        let content = col()
            .grow(1.0)
            .shrink()
            .min_h(0.0)
            .child(
                row()
                    .items_center()
                    .justify_between()
                    .px(5.0)
                    .border_sides([0.0, 0.0, 1.0, 0.0], p.edge)
                    .child(
                        row()
                            .role("tablist")
                            .focus_group()
                            .label("Response views")
                            .children(
                                [ResponseView::Body, ResponseView::Raw, ResponseView::Headers]
                                    .into_iter()
                                    .map(|view| {
                                        tab(
                                            format!("view-{}", view.label().to_ascii_lowercase()),
                                            view.label(),
                                            state.response_view == view,
                                            p,
                                        )
                                        .on_press(
                                            move |s: &mut State| {
                                                s.response_view = view;
                                                s.notice.clear();
                                            },
                                        )
                                    }),
                            ),
                    )
                    .child(
                        button(
                            "copy",
                            if state.notice.is_empty() {
                                if viewing_headers {
                                    "Copy headers"
                                } else {
                                    "Copy raw"
                                }
                            } else {
                                &state.notice
                            },
                            None,
                            false,
                            p,
                        )
                        .on_press(State::copy_response),
                    ),
            )
            .child(
                kit.scroll_bar(
                    col()
                        .key("response-body")
                        .role("region")
                        .label("Response content")
                        .focusable(true)
                        .focus_ring(2.0, -2.0, p.accent)
                        .w_full()
                        .grow(1.0)
                        .shrink()
                        .min_h(0.0)
                        .padding(13.0)
                        .fill(p.input)
                        .scroll(SCROLL)
                        .child(payload),
                ),
            )
            .child(
                row()
                    .h(27.0)
                    .px(11.0)
                    .items_center()
                    .justify_between()
                    .border_sides([1.0, 0.0, 0.0, 0.0], p.edge)
                    .child(
                        caption(
                            if viewing_headers {
                                "HTTP response headers"
                            } else if result.content_type.is_empty() {
                                "Response text"
                            } else {
                                &result.content_type
                            },
                            p,
                        )
                        .shrink()
                        .truncate(),
                    )
                    .child(caption(
                        if result.truncated {
                            "Capture limited to 2 MiB"
                        } else if end < body.len() {
                            "32 KiB shown · Copy includes full capture"
                        } else {
                            ""
                        },
                        p,
                    )),
            );
        (top.child(status), content)
    } else {
        let (title, detail, tone) = if busy {
            (
                "Waiting for the server",
                "You can cancel the active request.",
                p.accent,
            )
        } else if d.outcome.is_empty() {
            (
                "No response yet",
                "Send a request to see the status, headers and body.",
                p.muted,
            )
        } else {
            ("Request did not complete", d.outcome.as_str(), p.danger)
        };
        (
            top,
            col()
                .grow(1.0)
                .shrink()
                .min_h(70.0)
                .center()
                .padding(12.0)
                .gap(5.0)
                .fill(p.input)
                .radial_gradient(
                    [0.5, 0.56],
                    [280.0, 150.0],
                    [
                        (0.0, p.accent.alpha(if p.light { 0.08 } else { 0.10 })),
                        (1.0, Color::TRANSPARENT),
                    ],
                )
                .child(response_arrival(
                    el().key(if busy {
                        "exchange-wait"
                    } else {
                        "exchange-status"
                    })
                    .size(46.0, 46.0)
                    .radius(13.0)
                    .fill(p.panel)
                    .border(1.0, p.edge)
                    .center()
                    .child(icon(&EXCHANGE, 28.0).color(tone)),
                ))
                .child(text(title).font(TITLE).color(p.text))
                .child(caption(detail, p).wrap()),
        )
    };
    col()
        .key("response")
        .w_full()
        .grow(1.0)
        .shrink()
        .min_h(131.0)
        .radius(12.0)
        .clip_rounded(12.0)
        .fill(p.panel)
        .border(1.0, p.edge)
        .child(top)
        .child(content)
}

fn sidebar(state: &State, p: &Palette) -> El {
    let request_row = |(index, draft): (usize, &crate::Draft)| {
        let title = draft.title();
        let current = index == state.selected && !state.import_open && !state.collections_open;
        row()
            .key(format!("request-{}", draft.id))
            .role("option")
            .label(format!("{} {title}", draft.method))
            .focus_selected(current)
            .focusable(true)
            .w_full()
            .h(35.0)
            .items_center()
            .gap(6.0)
            .px(8.0)
            .radius(12.0)
            .fill(if current { p.panel } else { Color::TRANSPARENT })
            .hover_fill(p.panel.mix(p.text, 0.05))
            .focus_ring(2.0, -1.0, p.accent)
            .child(
                text(&draft.method)
                    .font(SMALL.mono())
                    .color(method_color(&draft.method, p))
                    .w(45.0),
            )
            .child(
                text(title)
                    .font(LABEL)
                    .color(p.text)
                    .grow(1.0)
                    .shrink()
                    .min_w(0.0)
                    .truncate(),
            )
            .on_press(move |s: &mut State| s.select(index))
    };
    let mut grouped = BTreeMap::<(&str, &str), Vec<_>>::new();
    for (index, draft) in state.drafts.iter().enumerate() {
        grouped
            .entry((draft.collection.text.trim(), draft.folder.text.trim()))
            .or_default()
            .push((index, draft));
    }
    let show_groups = grouped
        .keys()
        .any(|(collection, folder)| !collection.is_empty() || !folder.is_empty());
    let group_count = grouped
        .keys()
        .map(|(collection, _)| *collection)
        .collect::<std::collections::BTreeSet<_>>()
        .len();
    let drafts = grouped
        .into_iter()
        .flat_map(|((collection, folder), group)| {
            let heading = if show_groups {
                let collection = if collection.is_empty() {
                    "Ungrouped"
                } else {
                    collection
                };
                let name = if folder.is_empty() {
                    collection.to_owned()
                } else {
                    format!("{collection} / {folder}")
                };
                Some(caption(name, p).px(7.0).truncate())
            } else {
                None
            };
            heading
                .into_iter()
                .chain(group.into_iter().map(request_row))
        });
    let history = state.history.iter().enumerate().map(|(slot, entry)| {
        let line = col()
            .key(format!("recent-{slot}"))
            .px(8.0)
            .py(5.0)
            .gap(2.0)
            .radius(6.0)
            .fill(p.panel.mix(
                status_color(entry.status, p),
                if p.light { 0.10 } else { 0.06 },
            ))
            .child(text(&entry.title).font(LABEL).color(p.text).truncate())
            .child(
                row()
                    .items_center()
                    .gap(6.0)
                    .child(text(&entry.method).font(SMALL.mono()).color(p.muted))
                    .child(
                        text(entry.status.to_string())
                            .font(SMALL.mono())
                            .color(status_color(entry.status, p)),
                    )
                    .child(caption(format!("{} ms", entry.elapsed_ms), p)),
            );
        if let Some(index) = state
            .drafts
            .iter()
            .position(|draft| draft.id == entry.draft_id)
        {
            line.role("button")
                .label(format!("Open request {}", entry.title))
                .focusable(true)
                .press_on_return()
                .hover_fill(p.panel)
                .focus_ring(2.0, -1.0, p.accent)
                .on_press_tx(move |s: &mut State, tx| {
                    s.select(index);
                    tx.focus_when_shown("request-name", true);
                })
        } else {
            line
        }
    });
    let recent = col()
        .key("recent-results")
        .gap(5.0)
        .grow(1.0)
        .shrink()
        .min_h(0.0)
        .scroll(SCROLL);
    col()
        .w_frac(0.22)
        .min_w(168.0)
        .max_w(256.0)
        .fill(p.rail)
        .linear_gradient(2.6, [(0.0, p.rail), (1.0, p.canvas)])
        .padding(10.0)
        .gap(7.0)
        .border_sides([0.0, 1.0, 0.0, 0.0], p.edge)
        .child(button("new", "New request", Some(&PLUS), false, p).on_press_tx(State::new_draft))
        .child(
            button("import", "Import Postman", Some(&IMPORT), false, p)
                .on_press_tx(State::open_import),
        )
        .child(if state.import_open || state.environment_open {
            text("Collections").font(LABEL).color(p.text).px(6.0)
        } else {
            button(
                "collections",
                &format!("Collections  ·  {group_count}"),
                None,
                false,
                p,
            )
            .label("Browse collections")
            .on_press_tx(|s: &mut State, tx| {
                s.collections_open = true;
                s.menu = None;
                tx.focus_when_shown(format!("card-{}", s.draft().id), true);
            })
        })
        .child(
            col()
                .key("request-list")
                .role("listbox")
                .label("Requests")
                .focus_group()
                .focus_follows()
                .gap(3.0)
                .max_h(181.0)
                .shrink()
                .scroll(SCROLL)
                .children(drafts),
        )
        .child(
            row()
                .items_center()
                .h(26.0)
                .px(4.0)
                .border_sides([1.0, 0.0, 0.0, 0.0], p.edge)
                .child(text("Recent results").font(LABEL).color(p.text)),
        )
        .child(if state.history.is_empty() {
            recent.child(caption("No requests sent", p))
        } else {
            recent.children(history)
        })
        .child(if state.store.is_some() {
            col()
                .gap(4.0)
                .child(
                    button("save-workspace", "Save workspace", None, false, p)
                        .on_press(State::save_workspace),
                )
                .child(caption(state.workspace_status(), p).wrap())
        } else {
            caption(state.workspace_status(), p).wrap()
        })
}

fn collection_board(state: &State, p: &Palette) -> El {
    let mut groups = BTreeMap::<&str, Vec<El>>::new();
    for (index, draft) in state.drafts.iter().enumerate() {
        let collection = draft.collection.text.trim();
        let tone = method_color(&draft.method, p);
        let wash = if p.light {
            color(match draft.method.as_str() {
                "GET" => "#e2e1fc",
                "POST" => "#d7f3e7",
                "PUT" => "#fff0d6",
                "PATCH" => "#f0def6",
                "DELETE" => "#fbe1e4",
                _ => "#e5eaf5",
            })
        } else {
            p.panel.mix(tone, 0.22)
        };
        let card = col()
            .key(format!("card-{}", draft.id))
            .role("button")
            .label(format!("Open {} {}", draft.method, draft.title()))
            .focusable(true)
            .press_on_return()
            .w(188.0)
            .min_h(100.0)
            .padding(10.0)
            .gap(7.0)
            .radius(10.0)
            .fill(wash)
            .hover_fill(wash.mix(p.panel, 0.22))
            .focus_ring(2.0, -2.0, p.accent)
            .child(text(&draft.method).font(SMALL.mono()).color(p.text))
            .child(text(draft.title()).font(TITLE).color(p.text).truncate())
            .child(
                row()
                    .px(7.0)
                    .h(22.0)
                    .items_center()
                    .radius(5.0)
                    .fill(p.panel.alpha(0.77))
                    .child(caption(
                        draft
                            .response
                            .as_ref()
                            .map(|r| format!("{} · {} ms", r.status, r.elapsed_ms))
                            .unwrap_or_else(|| {
                                if draft.outcome.is_empty() {
                                    "No response".into()
                                } else {
                                    "Request did not complete".into()
                                }
                            }),
                        p,
                    )),
            )
            .on_press_tx(move |s: &mut State, tx| {
                s.select(index);
                tx.focus_when_shown("request-name", true);
            });
        groups
            .entry(if collection.is_empty() {
                "Ungrouped"
            } else {
                collection
            })
            .or_default()
            .push(card);
    }
    col()
        .key("collection-board")
        .grow(1.0)
        .min_h(0.0)
        .scroll(SCROLL)
        .gap(12.0)
        .child(
            text("Collections")
                .font(TextStyle::new(25.0, 650.0))
                .color(p.text),
        )
        .children(groups.into_iter().map(|(name, cards)| {
            col()
                .w_full()
                .padding(10.0)
                .gap(9.0)
                .radius(12.0)
                .border(1.0, p.edge)
                .fill(p.input)
                .child(
                    text(format!("{name}  ·  {}", cards.len()))
                        .font(LABEL)
                        .color(p.text),
                )
                .child(row().w_full().flex_wrap().gap(8.0).children(cards))
        }))
}

fn import_view(state: &State, p: &Palette) -> El {
    col()
        .gap(11.0)
        .child(
            text("Import Postman collection")
                .font(TextStyle::new(23.0, 650.0))
                .color(p.text),
        )
        .child(
            caption(
                "Paste a Collection v2 export to open editable drafts with methods and URLs.",
                p,
            )
            .wrap(),
        )
        .child(
            editor_text(
                "Postman collection",
                &state.import_text,
                "Paste collection JSON",
                115.0,
                p,
            )
            .secure()
            .on_edit(|s: &mut State| &mut s.import_text),
        )
        .child(
            row()
                .gap(8.0)
                .child(
                    button(
                        "import-submit",
                        "Open request drafts",
                        Some(&IMPORT),
                        true,
                        p,
                    )
                    .on_press_tx(State::import),
                )
                .child(
                    button("import-cancel", "Cancel", None, false, p)
                        .on_press_tx(State::dismiss_import),
                ),
        )
        .child(
            text(&state.import_status)
                .font(LABEL)
                .color(p.danger)
                .wrap(),
        )
}

pub fn view(state: &State, _: &mut Cx<State>) -> El {
    let p = palette(&state.theme);
    let kit = Kit::from_palette_focus(
        PaletteSeed {
            bg: p.canvas,
            fg: p.text,
            accent: p.accent,
        },
        PaletteFocus::Accent,
    );
    let mut layers = Vec::new();
    let theme = select("theme", "Color scheme", THEMES, &state.theme, 143.0, state)
        .on_choose(|s: &mut State, value, _| {
            s.theme = value.into();
            s.menu = None;
        })
        .build(&kit, &mut layers)
        .press_on_return();
    let draft = state.draft();
    let collection = draft.collection.text.trim();
    let location = if collection.is_empty() {
        "Local workspace"
    } else {
        collection
    };
    let top = row()
        .h(54.0)
        .items_center()
        .fill(p.rail.alpha(0.75))
        .backdrop_blur(10.0)
        .border_sides([0.0, 0.0, 1.0, 0.0], p.edge)
        .child(
            row()
                .w_frac(0.22)
                .min_w(168.0)
                .max_w(256.0)
                .h_full()
                .items_center()
                .gap(9.0)
                .px(16.0)
                .fill(p.rail)
                .child(
                    el().size(31.0, 31.0)
                        .radius(9.0)
                        .center()
                        .fill(p.accent)
                        .child(icon(&RELAY, 24.0).color(p.ink)),
                )
                .child(
                    text("Relay")
                        .font(TextStyle::new(20.0, 670.0))
                        .color(p.text),
                ),
        )
        .child(
            text(location)
                .font(LABEL)
                .color(p.muted)
                .px(14.0)
                .grow(1.0)
                .shrink()
                .min_w(0.0)
                .truncate(),
        )
        .child({
            let mut controls = row().items_center().gap(8.0);
            if !state.import_open
                && !state.environment_open
                && !state.collections_open
                && !collection.is_empty()
            {
                controls = controls.child(environment_select(state, &kit, &mut layers));
            }
            controls.px(9.0).child(theme)
        });
    let workspace = col()
        .grow(1.0)
        .shrink()
        .min_w(0.0)
        .min_h(0.0)
        .padding(14.0)
        .gap(10.0)
        .fill(p.panel);
    let workspace = if state.collections_open {
        workspace.child(collection_board(state, &p))
    } else if state.import_open {
        workspace.child(import_view(state, &p))
    } else if state.environment_open {
        workspace.child(environments_view(state, &p, &kit, &mut layers))
    } else {
        let d = state.draft();
        let title = text_input(&d.name, TextStyle::new(27.0, 690.0))
            .key("request-name")
            .label("Request name")
            .single_line()
            .placeholder(format!("Request {}", d.id), p.text)
            .color(p.text)
            .grow(1.0)
            .min_w(0.0)
            .shrink()
            .h(35.0)
            .px(4.0)
            .radius(4.0)
            .hover_fill(p.panel)
            .focus_ring(2.0, -1.0, p.accent)
            .on_edit(|s: &mut State| &mut s.draft_mut().name);
        let mut heading = row().items_center().gap(9.0).child(title).child(
            el().px(7.0)
                .h(22.0)
                .center()
                .radius(5.0)
                .border(1.0, p.edge)
                .fill(p.panel.alpha(0.80))
                .child(caption("Ctrl+Enter", &p)),
        );
        if state.drafts.len() > 1 && !state.active.as_ref().is_some_and(|(id, _)| *id == d.id) {
            heading = heading.child(
                close_button("close".into(), "Close request", &p).on_press_tx(State::close_draft),
            );
        }
        let mut work = workspace.child(heading);
        if !state.response_focused {
            work = work.child(composer(state, &p, &kit, &mut layers));
        } else if state.active_draft_index() == Some(state.selected) {
            work = work
                .child(button("request-action", "Cancel", None, false, &p).on_press(State::cancel));
        }
        if state.notice.starts_with("Imported ") {
            work = work.child(caption(&state.notice, &p));
        }
        work.child(response(state, &p, &kit))
    };
    col()
        .w_full()
        .h_full()
        .fill(p.canvas)
        .linear_gradient(
            1.82,
            [
                (0.0, p.rail),
                (0.38, p.canvas.mix(p.accent, 0.035)),
                (0.76, p.canvas),
                (1.0, p.panel),
            ],
        )
        .on_key_preview(crate::shortcut)
        .child(top)
        .child(
            row()
                .w_full()
                .grow(1.0)
                .shrink()
                .min_h(0.0)
                .child(sidebar(state, &p))
                .child(workspace),
        )
        .children(layers)
}
