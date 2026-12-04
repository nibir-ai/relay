import { useEffect, useLayoutEffect, useRef, useState, type ReactNode } from "react";
import { createPortal } from "react-dom";
import { FolderOpen } from "lucide-react";
import { Catalog } from "./wasm/workspace";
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
  const [visible, setVisible] = useState("");
  const host = useRef<HTMLDivElement>(null);
  const catalog = useRef<Catalog | null>(null);
  const [slots, setSlots] = useState<{intro: Element; detail: Element} | null>(null);
  const model = JSON.stringify({
    selected, search, loading, ready: !!snapshot, writable: !busy && workspace.status_sync?.can_write !== false,
    routes: (snapshot?.endpoints ?? []).map(e => ({
      id: e.id, method: e.method, path: e.path, summary: e.summary, group: e.tags[0] ?? "Default",
      tags: e.tags, status: workspace.endpoints[e.id]?.progress ?? "done",
      protected: e.security.length > 0, auth: authModes[e.id] ?? "Workspace bearer",
    })),
  });
  const action = useRef((event: string, id: string, value: string) => {});
  action.current = (event, id, value) => {
    if (event === "visible") { setVisible(id); return; }
    if (event === "select") { select(id); return; }
    if (event === "search") { setSearch(id); return; }
    const endpoint = snapshot?.endpoints.find(e => e.id === id);
    if (!endpoint) return;
    if (event === "auth") authorize(endpoint);
    if (event === "status") update(endpoint, value as Progress);
  };
  useLayoutEffect(() => {
    const instance = new Catalog(host.current!, model,
      (event: string, id: string, value: string) => action.current(event, id, value),
      (intro: Element, detail: Element, input: HTMLInputElement) => {
        searchRef.current = input;
        setSlots({intro, detail});
      });
    catalog.current = instance;
    return () => { catalog.current = null; instance.close(); instance.free(); };
  }, []);
  useLayoutEffect(() => { catalog.current?.update(model); }, [model]);
  const active = snapshot?.endpoints.find(e => e.id === selected && e.id === visible);
  const meta = active ? workspace.endpoints[active.id] : undefined;
  const inspectorTitle = useRef<HTMLHeadingElement>(null);
  useEffect(() => {
    if (active && window.matchMedia?.("(max-width: 820px)").matches) inspectorTitle.current?.focus();
  }, [active?.id]);
  return <><div ref={host} className="rust-workspace" />
    {slots && createPortal(intro, slots.intro)}
    {slots && active && createPortal(
        <section className={`operation inspection-pane is-expanded method-${active.method.toLowerCase()}`}
          aria-label="Endpoint inspector" id={`operation-${encodeURIComponent(active.id)}`} key={active.id}>
          <button className="index-back secondary-button" onClick={() => {
            select("");
            catalog.current?.back();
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
    , slots.detail)}
  </>;
}
