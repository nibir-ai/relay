import { cleanup, fireEvent, render, screen, waitFor } from "@testing-library/react";
import { afterEach, expect, it, vi } from "vitest";
import Playground from "./Playground";
import {SessionHistory,historyCapture} from "./history";
import { api } from "./api";
import type { Endpoint, Health, Snapshot, PlaygroundDraft } from "./types";

vi.mock("./api", () => ({ api: { execute: vi.fn() } }));
afterEach(() => {
  cleanup();
  vi.clearAllMocks();
});
it("moves response-tab selection and focus with arrows, Home and End without sending", async () => {
  vi.mocked(api.execute).mockResolvedValue({status:200,reason:"OK",body:'{"role":"user"}',headers:{"content-type":"application/json"},duration_ms:2,bytes:15,truncated:false,content_type:"application/json",url:"/login",method:"POST"});
  render(<Playground endpoint={endpoint} health={health} snapshot={snapshot}/>);
  fireEvent.click(screen.getByRole("button",{name:"Execute request"}));
  const body=await screen.findByRole("tab",{name:"Body"});
  const raw=screen.getByRole("tab",{name:"Raw"});
  const headers=screen.getByRole("tab",{name:"Headers"});
  const request=screen.getByRole("tab",{name:"Request"});
  const tabs=[body,raw,headers,request];
  body.focus();
  for (const [key,target] of [["ArrowRight",raw],["End",request],["ArrowRight",body],["ArrowLeft",request],["Home",body],["ArrowLeft",request],["ArrowLeft",headers]] as const) {
    fireEvent.keyDown(document.activeElement!,{key});
    expect(target).toHaveFocus();
    for(const tab of tabs) {
      expect(tab).toHaveAttribute("aria-selected",String(tab===target));
      expect(tab).toHaveAttribute("tabindex",tab===target?"0":"-1");
    }
    const panel=screen.getByRole("tabpanel",{name:`${target.textContent} response`});
    expect(target).toHaveAttribute("aria-controls",panel.id);
  }
  fireEvent.click(raw);
  expect(raw).toHaveAttribute("tabindex","0");
  expect(screen.getByRole("button",{name:"Wrap lines"})).not.toHaveAttribute("tabindex","-1");
  expect(api.execute).toHaveBeenCalledTimes(1);
});
const endpoint: Endpoint = {
  id: "POST /login",
  method: "POST",
  path: "/login",
  summary: "Login",
  description: "",
  tags: ["Auth"],
  deprecated: false,
  parameters: [],
  security: [],
  fingerprint: "abc",
  responses: { "200": { description: "Success" } },
  requestBody: {
    required: true,
    content: {
      "application/json": {
        schema: {
          type: "object",
          properties: {
            email: { type: "string", examples: ["alex@example.com"] },
          },
          required: ["email"],
        },
      },
    },
  },
};
const health: Health = {
  mode: "local",
  csrf_token: "token",
  base_url: "http://127.0.0.1:8000",
  spec_url: "http://127.0.0.1:8000/openapi.json",
  version: "0.1",
};
const snapshot: Snapshot = {
  title: "Demo",
  version: "0.1",
  endpoints: [endpoint],
  hash: "abc",
  securitySchemes: {},
};
it("selects named examples without replacing edits until explicitly applied", () => {
  const withExamples={...endpoint,requestBody:{required:true,content:{"application/json":{examples:{first:{value:{email:"first"}},second:{value:{email:"second"}}}},"text/plain":{example:"plain"}}}};
  render(<Playground endpoint={withExamples} health={health} snapshot={snapshot}/>);
  fireEvent.change(screen.getByLabelText("Request body"),{target:{value:'{"email":"edited"}'}});
  fireEvent.change(screen.getByLabelText("Spec request example"),{target:{value:"second"}});
  expect(screen.getByLabelText("Request body")).toHaveValue('{"email":"edited"}');
  fireEvent.click(screen.getByRole("button",{name:"Use selected example"}));
  expect(screen.getByLabelText("Request body")).toHaveValue('{\n  "email": "second"\n}');
  expect(api.execute).not.toHaveBeenCalled();
  fireEvent.change(screen.getByLabelText("Request content type"),{target:{value:"text/plain"}});
  expect(screen.getByLabelText("Request body")).toHaveValue('{\n  "email": "second"\n}');
});
it("marks missing required inputs without sending a request", async () => {
  const required={...endpoint,parameters:[{name:"id",in:"path" as const,required:true,schema:{type:"integer"}}]};
  render(<Playground endpoint={required} health={health} snapshot={snapshot}/>);
  fireEvent.click(screen.getByRole("button",{name:"Execute request"}));
  expect(await screen.findByRole("alert")).toHaveTextContent("Enter a value for id");
  expect(screen.getByLabelText("id")).toHaveAttribute("aria-invalid","true");
  expect(screen.getByLabelText("id")).toHaveAccessibleDescription("Enter a value for id.");
  expect(api.execute).not.toHaveBeenCalled();
});
it("renders generated inputs and inspects genuine non-2xx responses without marking Ready", async () => {
  vi.mocked(api.execute).mockResolvedValue({
    status: 401,
    reason: "Unauthorized",
    body: '{"detail":"Invalid credentials"}',
    headers: { "content-type": "application/json" },
    duration_ms: 2,
    bytes: 32,
    truncated: false,
    content_type: "application/json",
    url: "http://127.0.0.1:8000/login",
    method: "POST",
  });
  render(
    <Playground endpoint={endpoint} health={health} snapshot={snapshot} />,
  );
  expect(screen.getByLabelText("email")).toHaveValue("alex@example.com");
  fireEvent.click(screen.getByRole("button", { name: /Execute request/ }));
  expect(await screen.findByText("401 Unauthorized")).toBeInTheDocument();
  expect(screen.getByLabelText("Endpoint progress")).toHaveValue("done");
  fireEvent.click(screen.getByRole("button", { name: "Response" }));
  expect(screen.getByRole("button", { name: "Response" })).toHaveAttribute("aria-pressed", "true");
  expect(screen.getByLabelText("email")).not.toBeVisible();
  expect(screen.getByRole("tabpanel", { name: "Body response" })).toBeVisible();
  fireEvent.click(screen.getByRole("button", { name: "Wrap lines" }));
  expect(screen.getByRole("tabpanel", { name: "Body response" })).toHaveClass("wrap-lines");
  fireEvent.click(screen.getByRole("button", { name: "Request" }));
  expect(api.execute).toHaveBeenCalledTimes(1);
  expect(screen.getByLabelText("email")).toBeVisible();
  expect(screen.getByLabelText("email")).toHaveValue("alex@example.com");
});
it("does not call execution for invalid JSON", async () => {
  render(
    <Playground endpoint={endpoint} health={health} snapshot={snapshot} />,
  );
  fireEvent.change(screen.getByLabelText("Request body"), {
    target: { value: "{" },
  });
  fireEvent.click(screen.getByRole("button", { name: /Execute request/ }));
  expect(await screen.findByRole("alert")).toHaveTextContent("Invalid JSON");
  expect(api.execute).not.toHaveBeenCalled();
});
it("keeps the last captured response when the next request has invalid inputs", async () => {
  vi.mocked(api.execute).mockResolvedValue({ status: 204, reason: "No Content", body: "", headers: {}, duration_ms: 1, bytes: 0, truncated: false, content_type: "", url: health.base_url + "/login", method: "POST" });
  render(<Playground endpoint={endpoint} health={health} snapshot={snapshot} />);
  fireEvent.click(screen.getByRole("button", { name: /Execute request/ }));
  await screen.findByText("204 No Content");
  expect(screen.getByText("Empty response body")).toBeInTheDocument();
  fireEvent.change(screen.getByLabelText("Request body"), { target: { value: "{" } });
  fireEvent.click(screen.getByRole("button", { name: /Execute request/ }));
  expect(await screen.findByRole("alert")).toHaveTextContent("Invalid JSON");
  expect(screen.getByText("204 No Content")).toBeInTheDocument();
  expect(api.execute).toHaveBeenCalledTimes(1);
});
it("isolates endpoint credentials from shared auth and restores them after switching endpoints", async () => {
  const shared = { token: "user-token", enabled: true };
  const cache = new Map<string, PlaygroundDraft>();
  vi.mocked(api.execute).mockResolvedValue({
    status: 200, reason: "OK", body: "{}", headers: {}, duration_ms: 1,
    bytes: 2, truncated: false, content_type: "application/json",
    url: "http://127.0.0.1:8000/login", method: "POST",
  });
  const props = { health, snapshot, auth: shared, draftCache: cache };
  const first = render(<Playground {...props} endpoint={endpoint} />);
  fireEvent.change(screen.getByLabelText("Authentication"), { target: { value: "Bearer token" } });
  fireEvent.change(screen.getByLabelText("Endpoint bearer token"), { target: { value: "Bearer admin-token" } });
  fireEvent.click(screen.getByRole("button", { name: "Execute request" }));
  await screen.findByText("200 OK");
  expect(vi.mocked(api.execute).mock.calls[0][1].headers.Authorization).toBe("Bearer admin-token");
  first.unmount();
  const second = render(<Playground {...props} endpoint={{ ...endpoint, id: "GET /me", method: "GET", path: "/me", requestBody: null }} />);
  fireEvent.click(screen.getByRole("button", { name: "Execute request" }));
  await screen.findByText("200 OK");
  expect(vi.mocked(api.execute).mock.calls[1][1].headers.Authorization).toBe("Bearer user-token");
  second.unmount();
  render(<Playground {...props} endpoint={endpoint} />);
  expect(screen.getByLabelText("Authentication")).toHaveValue("Bearer token");
  expect(screen.getByLabelText("Endpoint bearer token")).toHaveValue("Bearer admin-token");
  expect(shared).toEqual({ token: "user-token", enabled: true });
});

it("restores reviewed history inputs without executing or replacing current auth and response", async()=>{
 const history=new SessionHistory();
 vi.mocked(api.execute).mockResolvedValue({status:200,reason:"OK",body:'{"captured":true}',headers:{},duration_ms:2,bytes:17,truncated:false,content_type:"application/json",url:"http://127.0.0.1:8000/login",method:"POST"});
 const {rerender}=render(<Playground endpoint={endpoint} health={health} snapshot={snapshot} history={history} auth={{token:"old-token",enabled:true}}/>);
 const original=(screen.getByLabelText("Request body") as HTMLTextAreaElement).value;
 fireEvent.click(screen.getByRole("button",{name:"Execute request"}));
 await waitFor(()=>expect(history.snapshot()).toHaveLength(1));
 rerender(<Playground endpoint={endpoint} health={health} snapshot={snapshot} history={history} auth={{token:"current-admin",enabled:true}}/>);
 fireEvent.change(screen.getByLabelText("Request body"),{target:{value:'{"email":"new@example.test"}'}});
 fireEvent.click(screen.getByText("Request history"));
 fireEvent.click(screen.getByRole("button",{name:"Review request 1"}));
 expect(screen.getByLabelText("Request body")).toHaveValue('{"email":"new@example.test"}');
 fireEvent.click(screen.getByRole("button",{name:"Restore inputs"}));
 expect(screen.getByLabelText("Request body")).toHaveValue(original);
 expect(api.execute).toHaveBeenCalledTimes(1);
 expect(screen.getByRole("tabpanel",{name:"Body response"})).toHaveTextContent('"captured"');
 fireEvent.click(screen.getByRole("button",{name:"Execute request"}));
 await waitFor(()=>expect(api.execute).toHaveBeenCalledTimes(2));
 expect(vi.mocked(api.execute).mock.calls[1][1].headers.Authorization).toBe('Bearer current-admin');
});
it("requires current-contract review and keeps the current body when restoring an older capture",()=>{
 const history=new SessionHistory();
 history.add(endpoint,historyCapture(endpoint,{},'{"email":"old@example.test"}','application/json',{},[]),null);
 render(<Playground endpoint={{...endpoint,fingerprint:'changed'}} health={health} snapshot={snapshot} history={history}/>);
 const body=(screen.getByLabelText("Request body") as HTMLTextAreaElement).value;
 fireEvent.click(screen.getByText("Request history"));fireEvent.click(screen.getByRole("button",{name:"Review request 1"}));
 expect(screen.getByRole("button",{name:"Restore inputs"})).toBeDisabled();
 fireEvent.click(screen.getByLabelText("I reviewed the current contract. Restore matching parameters only."));
 fireEvent.click(screen.getByRole("button",{name:"Restore inputs"}));
 expect(screen.getByLabelText("Request body")).toHaveValue(body);expect(api.execute).not.toHaveBeenCalled();
 fireEvent.click(screen.getByText("Request history"));fireEvent.click(screen.getByRole("button",{name:"Clear all history"}));expect(history.snapshot()).toHaveLength(0);
});

it("keeps response checks session-local across closing an endpoint without executing or changing progress", async()=>{
 const draftCache=new Map<string,PlaygroundDraft>(); const progress=vi.fn();
 vi.mocked(api.execute).mockResolvedValue({status:200,reason:"OK",body:'{"role":"user"}',headers:{},duration_ms:2,bytes:15,truncated:false,content_type:"application/json",url:"/login",method:"POST"});
 const props={endpoint,health,snapshot,draftCache,updateProgress:progress};
 const view=render(<Playground {...props}/>);
 fireEvent.click(screen.getByRole("button",{name:"Execute request"}));await waitFor(()=>expect(screen.getByRole("tabpanel",{name:"Body response"})).toHaveTextContent('"role"'));
 fireEvent.click(screen.getByText("Response checks"));fireEvent.click(screen.getByRole("button",{name:"Add check"}));
 fireEvent.change(screen.getByLabelText("Expected status"),{target:{value:"201"}});
 fireEvent.click(screen.getByRole("button",{name:"Check response"}));expect(screen.getByText("Failed")).toBeInTheDocument();
 fireEvent.keyDown(screen.getByLabelText("Expected status"),{ctrlKey:true,key:"Enter"});
 expect(api.execute).toHaveBeenCalledTimes(1);expect(progress).not.toHaveBeenCalled();
 expect(screen.getByRole("tabpanel",{name:"Body response"})).toHaveTextContent('"role"');
 view.unmount();render(<Playground {...props}/>);fireEvent.click(screen.getByText("Response checks"));
 expect(screen.getByLabelText("Expected status")).toHaveValue("201");expect(screen.queryByText("Failed")).not.toBeInTheDocument();
 cleanup();render(<Playground {...props} draftCache={new Map()}/>);fireEvent.click(screen.getByText("Response checks"));expect(screen.queryByLabelText("Expected status")).not.toBeInTheDocument();
});
