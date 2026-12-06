// Run one copy per terminal pane with the pinned Node from E00.
const assert = require("node:assert/strict");
const { once } = require("node:events");
const fs = require("node:fs/promises");
const http = require("node:http");
const os = require("node:os");
const path = require("node:path");
const readline = require("node:readline/promises");
const { chunk, openAgent } = require("./pi-acp-isolation.cjs");

function writeFixture(label) {
  let calls = 0;
  return (req, res) => {
    if (req.method !== "POST" || req.url !== "/" + label + "/v1/chat/completions" || ++calls > 2) {
      res.writeHead(400).end();
      return;
    }
    req.resume();
    res.writeHead(200, { "Content-Type": "text/event-stream" });
    if (calls === 1) {
      const tool = { index: 0, id: "fixture-write", type: "function", function: {
        name: "write", arguments: JSON.stringify({ path: "marker.txt", content: label }),
      } };
      res.write("data: " + JSON.stringify({ id: "chatcmpl-fixture", object: "chat.completion.chunk",
        model: "offline-test", choices: [{ index: 0, delta: { role: "assistant", tool_calls: [tool] },
          finish_reason: null }] }) + "\n\n");
      chunk(res, "", "tool_calls");
    } else {
      chunk(res, label + "-finished");
      chunk(res, "", "stop");
    }
    res.end("data: [DONE]\n\n");
  };
}

async function main() {
  const label = process.argv[2];
  assert.ok(["alpha", "beta"].includes(label), "pass alpha or beta");
  const warp = process.argv[3] && path.resolve(process.argv[3]);
  const root = await fs.mkdtemp(path.join(os.tmpdir(), "warp-pi-pane-" + label + "-"));
  const marker = path.join(root, label, "marker.txt");
  const children = [];
  const input = readline.createInterface({ input: process.stdin, output: process.stdout });
  let decision;
  const server = http.createServer(writeFixture(label));
  async function approve(params) {
    assert.equal(decision, undefined, "duplicate permission request");
    assert.equal(params.toolCall.title, "Fixture write");
    await assert.rejects(fs.stat(marker), { code: "ENOENT" });
    do {
      decision = (await input.question(label + " write pending [allow/deny/cancel]> ")).trim();
    } while (!["allow", "deny", "cancel"].includes(decision));
    await assert.rejects(fs.stat(marker), { code: "ENOENT" });
    if (decision === "cancel") return { outcome: "cancelled" };
    const kind = decision === "allow" ? "allow_once" : "reject_once";
    const option = params.options.find((item) => item.kind === kind);
    assert.ok(option);
    return { outcome: "selected", optionId: option.optionId };
  }
  try {
    server.listen(0, "127.0.0.1");
    await once(server, "listening");
    const agent = await openAgent(root, label, server.address().port, children, approve, warp);
    agent.prompt();
    const result = await agent.result(3);
    assert.ok(decision, "Pi finished without asking permission");
    assert.equal(result.stopReason, decision === "cancel" ? "cancelled" : "end_turn");
    if (decision === "allow") assert.equal(await fs.readFile(marker, "utf8"), label);
    else await assert.rejects(fs.stat(marker), { code: "ENOENT" });
    if (decision !== "cancel") assert.match(agent.text(), new RegExp(label + "-finished"));
    const closed = once(agent.child, "close");
    agent.input.end();
    assert.deepEqual(await closed, [0, null]);
    console.log("PASS", label, decision, result.stopReason, "marker", decision === "allow" ? "written" : "absent");
  } finally {
    input.close();
    for (const child of children) if (child.exitCode === null) child.kill();
    server.closeAllConnections();
    server.close();
    await fs.rm(root, { recursive: true, force: true, maxRetries: 5 });
  }
}
module.exports = { writeFixture };
if (require.main === module) main().catch((error) => { console.error(error); process.exitCode = 1; });
