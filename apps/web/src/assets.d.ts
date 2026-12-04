declare module "*?inline" { const value: string; export default value; }
declare module "*?raw" { const value: string; export default value; }
declare module "*.wasm?url&no-inline" { const url: string; export default url; }
