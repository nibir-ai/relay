import { useEffect, useRef, useState, type ReactNode } from "react";
import { ArrowUpRight, FolderOpen, LayoutGrid, Rows3, ChevronDown, ChevronsDownUp, ChevronsUpDown, LockKeyhole, Search, X } from "lucide-react";
import { Method } from "./Explorer";
import { progressLabels, progressValues } from "./progress";
import type { Endpoint, Progress, Snapshot, Workspace } from "./types";
import OperationContract from "./OperationContract";
import Handoff, { type NoteDraft } from "./Handoff";

export default function Operations({
  intro,
  snapshot,
  workspace,
  selected,
  select,
  search,
  setSearch,
  searchRef,
  loading,
  busy,
  update,
  render,
  authorize,
  authModes = {},
  authFocus = { id: "", revision: 0 },
  noteDrafts,
  saveNote,
}: {
  intro?: ReactNode;
  snapshot: Snapshot | null;
  workspace: Workspace;
  selected: string;
  select: (id: string) => void;
  search: string;
  setSearch: (value: string) => void;
  searchRef: React.RefObject<HTMLInputElement | null>;
  loading: boolean;
  busy: boolean;
  update: (endpoint: Endpoint, progress: Progress) => void;
  render: (endpoint: Endpoint, focusAuth: number) => ReactNode;
  authorize: (endpoint: Endpoint) => void;
  authModes?: Record<string, string>;
  authFocus?: { id: string; revision: number };
  noteDrafts?: Map<string, NoteDraft>;
  saveNote?: (endpoint: Endpoint, note: string) => Promise<void>;
}) {
  const [mobileOverview, setMobileOverview] = useState(false);
  const [layout, setLayout] = useState<"board" | "list">("board");
  const [method, setMethod] = useState("all");
  const [progress, setProgress] = useState<Progress | "all">("all");
  const [collapsed, setCollapsed] = useState(new Set<string>());
  const endpoints =
    snapshot?.endpoints.filter(
      (e) =>
        `${e.method} ${e.path} ${e.summary} ${e.tags.join(" ")}`
          .toLowerCase()
          .includes(search.toLowerCase()) &&
        (method === "all" || e.method === method) &&
        (progress === "all" ||
          (workspace.endpoints[e.id]?.progress ?? "done") === progress),
    ) ?? [];
  const groups = new Map<string, Endpoint[]>();
  for (const endpoint of endpoints) {
    const tag = endpoint.tags[0] ?? "Default";
    const group = groups.get(tag);
    if (group) group.push(endpoint);
    else groups.set(tag, [endpoint]);
  }
  const allClosed = groups.size > 0 && [...groups.keys()].every((tag) => collapsed.has(tag));
  function toggle(tag: string) {
    setCollapsed((previous) => {
      const next = new Set(previous);
      next.has(tag) ? next.delete(tag) : next.add(tag);
      return next;
    });
  }
  const active = endpoints.find((endpoint) => endpoint.id === selected && !collapsed.has(endpoint.tags[0] ?? "Default"));
  useEffect(() => {
    function resetNavigation() {
      setMethod("all");
      setProgress("all");
      setCollapsed(new Set());
      setSearch("");
    }
    window.addEventListener("hashchange", resetNavigation);
    return () => window.removeEventListener("hashchange", resetNavigation);
  }, [setSearch]);
  const inspectorTitle = useRef<HTMLHeadingElement>(null);
  useEffect(() => {
    if (active && window.matchMedia?.("(max-width: 820px)").matches) inspectorTitle.current?.focus();
  }, [active?.id]);
  const meta = active ? workspace.endpoints[active.id] : undefined;
  const groupCount = new Set(snapshot?.endpoints.map(e => e.tags[0] ?? "Default")).size;
  const counts = new Map<string, number>();
  for (const endpoint of snapshot?.endpoints ?? []) {
    counts.set(endpoint.method, (counts.get(endpoint.method) ?? 0) + 1);
  }
  return (
    <div className={`api-workbench ${active ? "has-selection" : mobileOverview ? "show-board" : ""}`}>
      <nav className="contract-index" aria-label="Endpoint catalog">
        <button className="overview-link" aria-current={!active ? "page" : undefined} disabled={!snapshot?.endpoints.length} onClick={() => { select(""); setMobileOverview(true); }}>
          <LayoutGrid size={16} aria-hidden="true" /> Overview
        </button>
        <h2 className="index-title"><FolderOpen size={18} aria-hidden="true" />Endpoints</h2>
        <div className="operation-toolbar">
          <label className="search">
            <Search size={17} />
            <input
              ref={searchRef}
              aria-label="Search endpoints"
              placeholder="Search endpoints…"
              value={search}
              onChange={(e) => setSearch(e.target.value)}
            />
            {search ? (
              <button aria-label="Clear search" onClick={() => setSearch("")}>
                <X size={15} />
              </button>
            ) : (
              <kbd>/</kbd>
            )}
          </label>
          <select
            aria-label="Filter by method"
            value={method}
            onChange={(e) => setMethod(e.target.value)}
          >
            <option value="all">All methods</option>
            {["GET", "POST", "PUT", "PATCH", "DELETE", "HEAD", "OPTIONS"].map(
              (m) => (
                <option key={m}>{m}</option>
              ),
            )}
          </select>
          <select
            aria-label="Filter by progress"
            value={progress}
            onChange={(e) => setProgress(e.target.value as Progress | "all")}
          >
            <option value="all">All statuses</option>
            {progressValues.map((p) => (
              <option key={p} value={p}>
                {progressLabels[p]}
              </option>
            ))}
          </select>
          <span className="operation-count">{endpoints.length} endpoints</span>
          <button
            className="secondary-button collapse-all"
            disabled={!groups.size}
            title={allClosed ? "Open all API categories" : "Close all API categories"}
            onClick={() => {
              if (!allClosed) select("");
              setCollapsed((previous) => {
                const next = new Set(previous);
                for (const tag of groups.keys()) {
                  if (allClosed) next.delete(tag);
                  else next.add(tag);
                }
                return next;
              });
            }}
          >
            {allClosed ? <ChevronsUpDown size={16} /> : <ChevronsDownUp size={16} />}
            {allClosed ? "Open all" : "Close all"}
          </button>
        </div>
        {loading && !snapshot ? (
          <div className="list-skeleton" aria-label="Loading API">
            <span />
            <span />
            <span />
          </div>
        ) : !endpoints.length ? (
          <div className="empty-list">
            <h2>{snapshot ? "No matching endpoints" : "No API loaded"}</h2>
            <p>
              {snapshot
                ? "Try another search or clear the filters."
                : "Start your backend, then use Sync to load its OpenAPI contract."}
            </p>
            {snapshot && (
              <button
                className="secondary-button"
                onClick={() => {
                  setSearch("");
                  setMethod("all");
                  setProgress("all");
                }}
              >
                Clear filters
              </button>
            )}
          </div>
        ) : (
          [...groups].map(([tag, routes]) => (
            <section className="api-category" key={tag}>
              <h2>
                <button
                  className="category-heading"
                  aria-expanded={!collapsed.has(tag)}
                  onClick={() => toggle(tag)}
                >
                  <span>
                    {tag}
                    <small>{routes.length}</small>
                  </span>
                  <ChevronDown
                    size={18}
                    className={collapsed.has(tag) ? "is-collapsed" : ""}
                  />
                </button>
              </h2>
              {!collapsed.has(tag) &&
                routes.map((endpoint) => {
                  const meta = workspace.endpoints[endpoint.id];
                  const status = meta?.progress ?? "done";
                  const open = selected === endpoint.id;
                  return (
                    <article
                      className={`operation method-${endpoint.method.toLowerCase()} ${open ? "is-selected" : ""}`}
                      key={endpoint.id}
                    >
                      <div className="operation-row">
                        <button
                          className="operation-toggle"
                          aria-expanded={open}
                          aria-controls={`operation-${encodeURIComponent(endpoint.id)}`}
                          onClick={() => {
                            select(open ? "" : endpoint.id);
                          }}
                        >
                          <Method method={endpoint.method} />
                          <span className="operation-heading" title={meta?.source?.created_by ? `Introduced by ${meta.source.created_by.name}` : undefined}>
                            <code>{endpoint.path}</code>
                          </span>
                          <span className="operation-summary">
                            {endpoint.summary}
                          </span>
                          <ChevronDown
                            size={17}
                            className={open ? "" : "is-collapsed"}
                          />
                        </button>
                        <button
                          className={`endpoint-auth-button ${authModes[endpoint.id] && authModes[endpoint.id] !== "Workspace bearer" ? "has-override" : ""}`}
                          aria-label={`Configure auth for ${endpoint.method} ${endpoint.path}`}
                          title={authModes[endpoint.id] ?? (endpoint.security.length ? "Authentication required" : "Use shared bearer or override for this endpoint")}
                          onClick={() => authorize(endpoint)}
                        >
                          <LockKeyhole size={14} />
                          {authModes[endpoint.id] === "None" ? "No auth" : authModes[endpoint.id] === "Bearer token" ? "Bearer" : authModes[endpoint.id] === "API key" ? "API key" : authModes[endpoint.id] === "Basic" ? "Basic" : "Auth"}
                        </button>
                        <label className={`progress-select ${status}`}>
                          <span className={`progress-dot ${status}`} />
                          <select
                            aria-label={`Status for ${endpoint.method} ${endpoint.path}`}
                            value={status}
                            disabled={busy || workspace.status_sync?.can_write === false}
                            title={workspace.status_sync?.can_write === false ? "Read-only project access" : undefined}
                            onChange={(e) =>
                              update(endpoint, e.target.value as Progress)
                            }
                          >
                            {progressValues.map((p) => (
                              <option key={p} value={p}>
                                {progressLabels[p]}
                              </option>
                            ))}
                          </select>
                        </label>
                      </div>
                    </article>
                  );
                })}
            </section>
          ))
        )}
      </nav>
      <div className="workspace-sheet">
      {intro}
      {active ? (
        <section className={`operation inspection-pane is-expanded method-${active.method.toLowerCase()}`}
          aria-label="Endpoint inspector" id={`operation-${encodeURIComponent(active.id)}`} key={active.id}>
          <button className="index-back secondary-button" onClick={() => {
            select("");
            setMobileOverview(false);
            requestAnimationFrame(() => searchRef.current?.focus());
          }}>Back to endpoints</button>
          <header className="inspector-heading">
            <span className="inspector-breadcrumb"><FolderOpen size={14} aria-hidden="true" />{active.tags[0] ?? "Endpoints"}</span>
            <h2 ref={inspectorTitle} tabIndex={-1}>{active.summary || active.path}</h2>
            {active.description && active.description !== active.summary && <p>{active.description}</p>}
          </header>
          <div className="operation-content">
            {meta?.contract_changed && <div className="contract-notice" role="status">
              <strong>Contract changed — review required</strong>
              <p>{meta.changed_sections?.length ? `Changed: ${meta.changed_sections.join(", ")}.` : "The current contract differs from the recorded status."} Retest and explicitly choose a status after review.</p>
              <small>This comparison does not classify breaking changes.</small>
            </div>}
            <OperationContract endpoint={active} />
            {render(active, authFocus.id === active.id ? authFocus.revision : 0)}
            <div className="operation-description">
              {meta?.updated_by && (
                <small>
                  {meta.contract_changed
                    ? "Previous status by"
                    : "Status updated by"}{" "}
                  {meta.updated_by.name}
                </small>
              )}
              {meta?.updated_at && <small>Updated <time dateTime={meta.updated_at}>{new Date(meta.updated_at).toLocaleString()}</time></small>}
            </div>
            {meta?.source && <div className="operation-source">
              {meta.source.created_by && <span>Introduced by {meta.source.created_by.name}</span>}
              {!meta.source.created_by && <span>{meta.source.state === "uncommitted" ? "Not committed" : "Git author unavailable"}</span>}
              {meta.source.last_changed_by && <span>Last committed change by {meta.source.last_changed_by.name}</span>}
              {meta.source.state === "uncommitted" && <span>Uncommitted changes</span>}
              {meta.source.file && <code title={meta.source.commit}>{meta.source.file}:{meta.source.line}</code>}
            </div>}
            {noteDrafts && saveNote && <Handoff key={active.id} endpoint={active} meta={meta} activity={workspace.activity}
              drafts={noteDrafts} save={(note) => saveNote(active, note)} busy={busy} />}

          </div>
        </section>
      ) : snapshot && snapshot.endpoints.length > 0 ? (
        <section className="contract-overview" aria-label="API overview">
          <button className="index-back secondary-button" onClick={() => { setMobileOverview(false); requestAnimationFrame(() => searchRef.current?.focus()); }}>Back to endpoints</button>
          <header className="board-heading">
            <div><h2>API overview</h2><p>{snapshot.endpoints.length} endpoints in {groupCount} {groupCount === 1 ? "group" : "groups"}</p></div>
            <div className="layout-control" role="group" aria-label="Catalog layout">
              <button aria-pressed={layout === "board"} onClick={() => setLayout("board")}><LayoutGrid size={14} />Board</button>
              <button aria-pressed={layout === "list"} onClick={() => setLayout("list")}><Rows3 size={14} />List</button>
            </div>
          </header>
          <div className="overview-methods" role="group" aria-label="HTTP methods">
            <button aria-pressed={method === "all"} onClick={() => setMethod("all")}>All methods</button>
            {[...counts].map(([verb, count]) => <button key={verb} aria-pressed={method === verb}
              aria-label={`Filter ${verb} endpoints`} onClick={() => setMethod(method === verb ? "all" : verb)}>
              {verb}<span>{count}</span>
            </button>)}
          </div>
          {!groups.size && <p className="empty-list">No endpoints match the current filters.</p>}
          <div className={`group-directory layout-${layout}`}>
            {[...groups].map(([tag, routes]) => {
              function openRoute(id: string) {
                setCollapsed(previous => { const next = new Set(previous); next.delete(tag); return next; });
                select(id);
              }
              return <section key={tag} className="route-group">
                <button className="board-group-title" aria-label={`Browse ${tag} endpoints`} onClick={() => openRoute(routes[0].id)}>
                  <FolderOpen size={16} aria-hidden="true" /><strong>{tag}</strong><span>{routes.length}</span>
                </button>
                <div className="route-cards">
                  {routes.map(route => {
                    const status = workspace.endpoints[route.id]?.progress ?? "done";
                    return <button className={`route-preview method-${route.method.toLowerCase()}`} key={route.id}
                      aria-label={`Inspect ${route.method} ${route.path}`} onClick={() => openRoute(route.id)}>
                      <span className="card-method"><Method method={route.method} /><ArrowUpRight size={15} aria-hidden="true" /></span>
                      <strong>{route.summary || route.path}</strong>
                      <code>{route.path}</code>
                      <span className="card-state"><i className={`progress-dot ${status}`} />{progressLabels[status]}
                        {route.security.length > 0 && <LockKeyhole size={12} aria-label="Authentication required" />}</span>
                    </button>;
                  })}
                </div>
              </section>;
            })}
          </div>
        </section>
      ) : null}
      </div>
    </div>
  );
}
