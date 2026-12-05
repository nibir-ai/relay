#![forbid(unsafe_code)]

use serde::Deserialize;
use std::{
    collections::{BTreeMap, BTreeSet},
    rc::Rc,
};
use wasm_bindgen::prelude::*;
use web_sys::{Element, HtmlInputElement, HtmlSelectElement};
use yew::prelude::*;

const METHODS: [&str; 7] = ["GET", "POST", "PUT", "PATCH", "DELETE", "HEAD", "OPTIONS"];
const STATUSES: [(&str, &str); 4] = [
    ("not_started", "Not started"),
    ("in_progress", "In progress"),
    ("done", "Done"),
    ("needs_fixing", "Needs fixing"),
];

#[derive(Clone, Default, Deserialize, PartialEq)]
struct Route {
    id: String,
    method: String,
    path: String,
    summary: String,
    group: String,
    status: String,
    auth: String,
    protected: bool,
    tags: Vec<String>,
}

#[derive(Clone, Default, Deserialize, PartialEq)]
struct Model {
    routes: Vec<Route>,
    selected: String,
    search: String,
    ready: bool,
    loading: bool,
    writable: bool,
}

#[derive(Clone, Properties, PartialEq)]
struct Props {
    model: Rc<Model>,
    action: Callback<(String, String, String)>,
    slots: Callback<(Element, Element, HtmlInputElement)>,
}

#[wasm_bindgen]
pub struct Catalog {
    handle: Option<yew::AppHandle<Workspace>>,
    props: Props,
}

#[wasm_bindgen]
impl Catalog {
    #[wasm_bindgen(constructor)]
    pub fn new(
        root: Element,
        data: &str,
        action: js_sys::Function,
        slots: js_sys::Function,
    ) -> Result<Catalog, JsError> {
        let props = Props {
            model: Rc::new(serde_json::from_str(data)?),
            action: Callback::from(move |(event, id, value): (String, String, String)| {
                if let Err(error) =
                    action.call3(&JsValue::NULL, &event.into(), &id.into(), &value.into())
                {
                    wasm_bindgen::throw_val(error);
                }
            }),
            slots: Callback::from(
                move |(intro, detail, input): (Element, Element, HtmlInputElement)| {
                    if let Err(error) = slots.call3(&JsValue::NULL, &intro, &detail, &input) {
                        wasm_bindgen::throw_val(error);
                    }
                },
            ),
        };
        let handle = yew::Renderer::with_root_and_props(root, props.clone()).render();
        Ok(Self {
            handle: Some(handle),
            props,
        })
    }
    pub fn update(&mut self, data: &str) -> Result<(), JsError> {
        let model: Model = serde_json::from_str(data)?;
        if model != *self.props.model {
            self.props.model = Rc::new(model);
            if let Some(handle) = self.handle.as_mut() {
                handle.update(self.props.clone());
            }
        }
        Ok(())
    }
    pub fn back(&self) {
        if let Some(handle) = self.handle.as_ref() {
            handle.send_message(Msg::Back);
        }
    }
    pub fn close(&mut self) {
        if let Some(handle) = self.handle.take() {
            handle.destroy();
        }
    }
}

fn glyph(path: &'static str) -> Html {
    html! {<svg width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.65" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d={path}/></svg>}
}
const GRID: &str = "M3 3h7v7H3z M14 3h7v7h-7z M3 14h7v7H3z M14 14h7v7h-7z";
const FOLDER: &str = "M3 7V5a1 1 0 0 1 1-1h5l2 3h8a2 2 0 0 1 2 2v2M3 8v11h16l3-9H8L5 15";
const ARROW: &str = "M6 18L18 6M7 6h11v11";
const LOCK: &str = "M7 10V7a5 5 0 0 1 10 0v3M4 10h16v11H4z";
const CHEVRON: &str = "m6 9 6 6 6-6";
fn method(verb: &str) -> Html {
    html! {<span class={format!("method method-{}",verb.to_ascii_lowercase())}>{verb}</span>}
}
fn status_label(value: &str) -> &str {
    STATUSES
        .iter()
        .find(|(key, _)| *key == value)
        .map_or(value, |(_, label)| *label)
}
#[derive(Properties, PartialEq)]
struct SelectProps {
    label: String,
    value: String,
    onchange: Callback<Event>,
    #[prop_or_default] disabled: bool,
    children: Children,
}

#[function_component]
fn SelectField(props: &SelectProps) -> Html {
    let node = use_node_ref();
    let select = node.clone();
    let value = props.value.clone();
    use_effect(move || {
        if let Some(input) = select.cast::<HtmlSelectElement>() {
            if input.value() != value { input.set_value(&value); }
        }
    });
    html!{<select ref={node} aria-label={props.label.clone()} disabled={props.disabled} onchange={props.onchange.clone()}>{for props.children.iter()}</select>}
}

fn options() -> Html {
    html!{<>{for STATUSES.iter().map(|(key,label)| html!{<option value={*key}>{*label}</option>})}</>}
}
fn matches(route: &Route, query: &str, verb: &str, status: &str) -> bool {
    (verb == "all" || route.method == verb)
        && (status == "all" || route.status == status)
        && (query.is_empty()
            || format!(
                "{} {} {} {}",
                route.method,
                route.path,
                route.summary,
                route.tags.join(" ")
            )
            .to_lowercase()
            .contains(query))
}

enum Msg {
    Method(String),
    Status(String),
    Layout(bool),
    Group(String),
    All,
    Overview,
    Back,
    Open(String),
    Reset,
}
struct Workspace {
    verb: String,
    status: String,
    list: bool,
    mobile_board: bool,
    collapsed: BTreeSet<String>,
    intro: NodeRef,
    detail: NodeRef,
    search: NodeRef,
    visible: String,
    _history: gloo_events::EventListener,
}
impl Component for Workspace {
    type Message = Msg;
    type Properties = Props;
    fn create(ctx: &Context<Self>) -> Self {
        let link = ctx.link().clone();
        let listener = gloo_events::EventListener::new(
            &web_sys::window().expect("browser"),
            "hashchange",
            move |_| link.send_message(Msg::Reset),
        );
        Self {
            verb: "all".into(),
            status: "all".into(),
            list: false,
            mobile_board: false,
            collapsed: BTreeSet::new(),
            intro: NodeRef::default(),
            detail: NodeRef::default(),
            search: NodeRef::default(),
            visible: String::new(),
            _history: listener,
        }
    }
    fn rendered(&mut self, ctx: &Context<Self>, first: bool) {
        if first {
            ctx.props().slots.emit((
                self.intro.cast().unwrap(),
                self.detail.cast().unwrap(),
                self.search.cast().unwrap(),
            ));
        }
        let visible = self.filtered(&ctx.props().model).into_iter()
            .find(|r| r.id == ctx.props().model.selected && !self.collapsed.contains(&r.group))
            .map(|r| r.id.clone()).unwrap_or_default();
        if visible != self.visible {
            self.visible = visible.clone();
            ctx.props().action.emit(("visible".into(),visible,String::new()));
        }
    }
    fn update(&mut self, ctx: &Context<Self>, msg: Msg) -> bool {
        let props = ctx.props();
        match msg {
            Msg::Method(value) => self.verb = value,
            Msg::Status(value) => self.status = value,
            Msg::Layout(list) => self.list = list,
            Msg::Group(name) => {
                if !self.collapsed.remove(&name) {
                    self.collapsed.insert(name);
                }
            }
            Msg::All => {
                let groups: BTreeSet<_> = self
                    .filtered(&props.model)
                    .iter()
                    .map(|r| r.group.clone())
                    .collect();
                if groups.is_subset(&self.collapsed) {
                    self.collapsed.retain(|g| !groups.contains(g));
                } else {
                    self.collapsed.extend(groups);
                    props
                        .action
                        .emit(("select".into(), String::new(), String::new()));
                }
            }
            Msg::Open(id) => {
                if let Some(route) = props.model.routes.iter().find(|r| r.id == id) {
                    self.collapsed.remove(&route.group);
                }
                props.action.emit(("select".into(), id, String::new()));
            }
            Msg::Overview | Msg::Back => {
                self.mobile_board = matches!(msg, Msg::Overview);
                props
                    .action
                    .emit(("select".into(), String::new(), String::new()));
            }
            Msg::Reset => {
                self.verb = "all".into();
                self.status = "all".into();
                self.collapsed.clear();
                props
                    .action
                    .emit(("search".into(), String::new(), String::new()));
            }
        }
        true
    }
    fn view(&self, ctx: &Context<Self>) -> Html {
        let p = ctx.props();
        let m = &p.model;
        let link = ctx.link();
        let routes = self.filtered(m);
        let mut groups: Vec<(&str, Vec<&Route>)> = Vec::new();
        let mut indices = BTreeMap::new();
        for route in &routes {
            let i = *indices.entry(route.group.as_str()).or_insert_with(|| {
                groups.push((&route.group, Vec::new()));
                groups.len() - 1
            });
            groups[i].1.push(route);
        }
        let active = routes
            .iter()
            .any(|r| r.id == m.selected && !self.collapsed.contains(&r.group));
        let all_closed =
            !groups.is_empty() && groups.iter().all(|(g, _)| self.collapsed.contains(*g));
        let onsearch = p.action.reform(|e: InputEvent| {
            (
                "search".into(),
                e.target_unchecked_into::<HtmlInputElement>().value(),
                String::new(),
            )
        });
        let clear = p
            .action
            .reform(|_: MouseEvent| ("search".into(), String::new(), String::new()));
        html! {
         <div class={classes!("api-workbench",active.then_some("has-selection"),(!active && self.mobile_board).then_some("show-board"))}>
          <nav class="contract-index" aria-label="Endpoint catalog">
           <button class="overview-link" aria-current={(!active).then_some("page")} disabled={m.routes.is_empty()} onclick={link.callback(|_|Msg::Overview)}>{glyph(GRID)}{"Overview"}</button>
           <h2 class="index-title">{glyph(FOLDER)}{"Endpoints"}</h2>
           <div class="operation-toolbar"><label class="search">{glyph("M16 16l5 5M18 10a8 8 0 1 0-16 0 8 8 0 1 0 16 0")}
            <input ref={self.search.clone()} aria-label="Search endpoints" placeholder="Search endpoints…" value={m.search.clone()} oninput={onsearch}/>
            if m.search.is_empty(){<kbd>{"/"}</kbd>} else {<button aria-label="Clear search" onclick={clear}>{"×"}</button>}
           </label>
           <SelectField label="Filter by method" value={self.verb.clone()} onchange={link.callback(|e:Event|Msg::Method(e.target_unchecked_into::<HtmlSelectElement>().value()))}>
            <option value="all" >{"All methods"}</option>{for METHODS.iter().map(|v|html!{<option value={*v}>{*v}</option>})}
           </SelectField>
           <SelectField label="Filter by progress" value={self.status.clone()} onchange={link.callback(|e:Event|Msg::Status(e.target_unchecked_into::<HtmlSelectElement>().value()))}>
            <option value="all">{"All statuses"}</option>{options()}</SelectField>
           <span class="operation-count">{format!("{} endpoints",routes.len())}</span>
           <button class="secondary-button collapse-all" disabled={groups.is_empty()} onclick={link.callback(|_|Msg::All)}>{if all_closed{"Open all"}else{"Close all"}}</button>
           </div>
           if routes.is_empty() {<div class="empty-list">{if m.loading && !m.ready {"Loading API"} else if m.ready {"No matching endpoints"}else{"No API loaded"}}
            if m.ready {<button class="secondary-button" onclick={link.callback(|_|Msg::Reset)}>{"Clear filters"}</button>}
           </div>}
           {for groups.iter().map(|(g,items)|{
            let group=g.to_string(); let expanded=!self.collapsed.contains(*g);
            html!{<section key={group.clone()} class="api-category"><h2><button class="category-heading" aria-expanded={expanded.to_string()} onclick={link.callback(move |_|Msg::Group(group.clone()))}>
             <span>{*g}<small>{items.len()}</small></span>{glyph(CHEVRON)}</button></h2>
             if expanded { {for items.iter().map(|r|self.row(ctx,r))} }
            </section>}
           })}
          </nav>
          <div class="workspace-sheet"><div ref={self.intro.clone()}></div>
           <div ref={self.detail.clone()} hidden={!active}></div>
           if !active && !m.routes.is_empty() {
            <section class="contract-overview" aria-label="API overview"><button class="index-back secondary-button" onclick={link.callback(|_|Msg::Back)}>{"Back to endpoints"}</button>
            <header class="board-heading"><div><h2>{"API overview"}</h2><p>{format!("{} endpoints in {} groups",m.routes.len(),m.routes.iter().map(|r|&r.group).collect::<BTreeSet<_>>().len())}</p></div>
             <div class="layout-control" role="group" aria-label="Catalog layout">
             <button aria-pressed={(!self.list).to_string()} onclick={link.callback(|_|Msg::Layout(false))}>{glyph(GRID)}{"Board"}</button>
             <button aria-pressed={self.list.to_string()} onclick={link.callback(|_|Msg::Layout(true))}>{glyph("M3 5h18M3 12h18M3 19h18")}{"List"}</button></div>
            </header>
            <div class="overview-methods" role="group" aria-label="HTTP methods">
             <button aria-pressed={(self.verb=="all").to_string()} onclick={link.callback(|_|Msg::Method("all".into()))}>{"All methods"}</button>
             {for METHODS.iter().filter_map(|verb|{let n=m.routes.iter().filter(|r|r.method==*verb).count(); let selected=self.verb==*verb;
              (n>0).then(||html!{<button class={format!("method-{}",verb.to_ascii_lowercase())} aria-pressed={selected.to_string()} aria-label={format!("Filter {verb} endpoints")} onclick={link.callback(move |_|Msg::Method(if selected{"all"}else{verb}.to_string()))}>{*verb}<span>{n}</span></button>})})}
            </div><div class={classes!("group-directory",if self.list{"layout-list"}else{"layout-board"})}>
             if groups.is_empty(){<p>{"No endpoints match the current filters."}</p>}
             {for groups.iter().map(|(g,items)|{let first=items[0].id.clone();html!{<section class="route-group" key={g.to_string()}>
              <button class="board-group-title" aria-label={format!("Browse {g} endpoints")} onclick={link.callback(move |_|Msg::Open(first.clone()))}>{glyph(FOLDER)}<strong>{*g}</strong><span>{items.len()}</span></button>
              <div class="route-cards">{for items.iter().map(|r|{
               let id=r.id.clone();html!{<button key={r.id.clone()} class={classes!("route-preview",format!("method-{}",r.method.to_ascii_lowercase()))}
                aria-label={format!("Inspect {} {}",r.method,r.path)} onclick={link.callback(move |_|Msg::Open(id.clone()))}>
                <span class="card-method">{method(&r.method)}{glyph(ARROW)}</span><strong>{if r.summary.is_empty(){&r.path}else{&r.summary}}</strong>
                <code>{&r.path}</code><span class="card-state"><i class={classes!("progress-dot",r.status.clone())}/>{status_label(&r.status)}if r.protected { {glyph(LOCK)} }</span></button>}
              })}</div></section>}})}
            </div></section>
           }
          </div>
         </div>
        }
    }
}
impl Workspace {
    fn filtered<'a>(&self, m: &'a Model) -> Vec<&'a Route> {
        let q = m.search.to_lowercase();
        m.routes
            .iter()
            .filter(|r| matches(r, &q, &self.verb, &self.status))
            .collect()
    }
    fn row(&self, ctx: &Context<Self>, r: &Route) -> Html {
        let p = ctx.props();
        let opened = r.id == p.model.selected;
        let select_id = if opened { String::new() } else { r.id.clone() };
        let auth_id = r.id.clone();
        let status_id = r.id.clone();
        html! {<article key={r.id.clone()} class={classes!("operation",format!("method-{}",r.method.to_ascii_lowercase()),opened.then_some("is-selected"))}>
        <div class="operation-row"><button class="operation-toggle" aria-expanded={opened.to_string()}
         aria-controls={format!("operation-{}",js_sys::encode_uri_component(&r.id).as_string().unwrap_or_default())} onclick={ctx.link().callback(move |_|Msg::Open(select_id.clone()))}>
         {method(&r.method)}<span class="operation-heading"><code>{&r.path}</code></span><span class="operation-summary">{&r.summary}</span>{glyph(CHEVRON)}</button>
        <button class="endpoint-auth-button" aria-label={format!("Configure auth for {} {}",r.method,r.path)} onclick={p.action.reform(move |_|("auth".into(),auth_id.clone(),String::new()))}>
         {glyph(LOCK)}{match r.auth.as_str(){"Bearer token"=>"Bearer","Basic"=>"Basic","API key"=>"API key","None"=>"No auth",_=>"Auth"}}</button>
        <label class={classes!("progress-select",r.status.clone())}><span class={classes!("progress-dot",r.status.clone())}/>
         <SelectField label={format!("Status for {} {}",r.method,r.path)} value={r.status.clone()} disabled={!p.model.writable}
           onchange={p.action.reform(move |e:Event|("status".into(),status_id.clone(),e.target_unchecked_into::<HtmlSelectElement>().value()))}>{options()}</SelectField>
        </label></div></article>}
    }
}
