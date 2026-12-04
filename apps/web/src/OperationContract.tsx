import { useState } from "react";
import type { Endpoint, Media } from "./types";

function Content({ content }: { content: Record<string, Media> }) {
  return Object.entries(content).map(([type, media]) => (
    <details className="contract-media" key={type}>
      <summary><code>{type}</code></summary>
      <pre>{JSON.stringify(media, null, 2)}</pre>
    </details>
  ));
}

export default function OperationContract({ endpoint }: { endpoint: Endpoint }) {
  const [open, setOpen] = useState(false);
  return (
    <details className="contract-reader" open={open} onToggle={e => setOpen(e.currentTarget.open)}>
      <summary>API contract</summary>
      {open && <div>
        {endpoint.parameters.length > 0 && <>
          <h3>Parameters</h3>
          {endpoint.parameters.map(parameter => (
            <details className="contract-media" key={parameter.in + ":" + parameter.name}>
              <summary><code>{parameter.name}</code> · {parameter.in}{parameter.required ? " · required" : ""}</summary>
              {parameter.description && <p>{parameter.description}</p>}
              <pre>{JSON.stringify(parameter, null, 2)}</pre>
            </details>
          ))}
        </>}
        {endpoint.requestBody && <>
          <h3>Request body{endpoint.requestBody.required ? " · required" : ""}</h3>
          <Content content={endpoint.requestBody.content} />
        </>}
        <h3>Documented responses</h3>
        {Object.entries(endpoint.responses).map(([code, response]) => (
          <section key={code}>
            <p><strong>{code}</strong> {response.description}</p>
            {response.content && <Content content={response.content} />}
          </section>
        ))}
      </div>}
    </details>
  );
}
