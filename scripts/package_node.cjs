const fs = require('node:fs');
const path = require('node:path');
const { spawnSync } = require('node:child_process');
const root=fs.realpathSync(path.resolve(__dirname,'..')), packageRoot=path.join(root,'packages/node');
const npm=path.join(path.dirname(process.execPath),'node_modules/npm/bin/npm-cli.js');
const npmBinary=fs.existsSync(npm)?process.execPath:'npm';
const npmPrefix=fs.existsSync(npm)?[npm]:[];
function run(args) {
  const result=spawnSync(npmBinary,[...npmPrefix,...args],{cwd:root,stdio:'inherit'});
  if (result.error) throw result.error;
  if (result.status!==0) throw new Error('npm command failed.');
}
run(['--prefix',path.join(root,'apps/web'),'run','build']);
const destination=path.join(packageRoot,'static');
if (fs.existsSync(destination)) {
  if (fs.realpathSync(destination)!==destination) throw new Error('Unexpected asset directory.');
  fs.rmSync(destination,{recursive:true});
}
fs.cpSync(path.join(root,'apps/web/dist'),destination,{recursive:true});
function runPnpm(args, cwd) {
  const options = {cwd, stdio: 'inherit'};
  const result = process.platform === 'win32'
    ? spawnSync(process.env.ComSpec ?? 'cmd.exe', ['/d', '/s', '/c', 'pnpm.cmd', ...args], options)
    : spawnSync('pnpm', args, options);
  if (result.error) throw result.error;
  if (result.status !== 0) throw new Error('pnpm command failed.');
}

const dist = path.join(root, 'dist');
fs.mkdirSync(dist, {recursive: true});
if (fs.realpathSync(dist) !== dist) throw new Error('Unexpected distribution directory.');
const staging = fs.mkdtempSync(path.join(dist, 'node-package-'));
const stageName = path.basename(staging);
if (!/^node-package-[A-Za-z0-9]+$/.test(stageName)) {
  throw new Error('Unexpected packaging directory name.');
}
const hoisted = '--config.node-linker=hoisted';
try {
  // Bundle the runtime graph pinned by the workspace lockfile for downstream installs.
  runPnpm(['--filter', 'relay-backend', hoisted, 'deploy', '--prod', '--offline',
    '--frozen-lockfile', '--ignore-scripts', path.join('dist', stageName)], root);
  runPnpm([hoisted, 'pack', '--pack-destination', '..'], staging);
} finally {
  if (fs.realpathSync(staging) !== staging) throw new Error('Unexpected packaging directory.');
  fs.rmSync(staging, {recursive: true});
}
