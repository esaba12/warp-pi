// Prepare isolated Pi homes. Warp owns ACP and shows each request in its desktop pane.
const { once } = require("node:events");
const fs = require("node:fs/promises");
const http = require("node:http");
const os = require("node:os");
const path = require("node:path");
const { adapter, prepareAgent } = require("./pi-acp-isolation.cjs");
const { writeFixture } = require("./pi-acp-pane.cjs");

const quote = (s) => "'" + s.replaceAll("'", "'\\''") + "'";

async function prepareAdapter(root, labels, port, approval) {
  const wrapper = path.join(root, "pi-fixture-acp");
  const script = ["#!/bin/sh", 'case "$(pwd -P)" in'];
  for (const label of labels) {
    const { home, env } = await prepareAgent(root, label, port, approval);
    const args = Object.entries(env).map(([k, v]) => quote(k + "=" + v));
    script.push(quote(home) + ") exec /usr/bin/env -i " + [...args, quote(process.execPath), quote(adapter)].join(" ") + " ;;");
  }
  script.push('*) echo "Use a prepared fixture directory" >&2; exit 1 ;;', "esac", "");
  await fs.writeFile(wrapper, script.join("\n"), { mode: 0o700 });
  return wrapper;
}

async function main() {
  const root = await fs.realpath(await fs.mkdtemp(path.join(os.tmpdir(), "warp-pi-native-")));
  const labels = ["alpha", "beta", "deny"];
  const routes = new Map(labels.map(label => ["/" + label + "/v1/chat/completions", writeFixture(label)]));
  const server = http.createServer((req, res) => {
    const route = routes.get(req.url);
    if (route) route(req, res);
    else res.writeHead(404).end();
  });
  try {
    server.listen(0, "127.0.0.1");
    await once(server, "listening");
    const wrapper = await prepareAdapter(root, labels, server.address().port, true);
    console.log("WARP_PI_FIXTURE_ADAPTER=" + quote(wrapper));
    for (const label of labels) console.log("cd " + quote(path.join(root, label)));
    console.log("Keep this process open until marker checks finish. Ctrl-C cleans up the fixture.");
    await Promise.race([once(process, "SIGINT"), once(process, "SIGTERM")]);
  } finally {
    server.closeAllConnections();
    server.close();
    await fs.rm(root, { recursive: true, force: true, maxRetries: 5 });
  }
}
module.exports = { prepareAdapter };
if (require.main === module) main().catch(error => { console.error(error); process.exitCode = 1; });
