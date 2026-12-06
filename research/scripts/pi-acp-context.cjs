// Run with the pinned Node. The Rust test uses Warp's in-memory window manager.
const assert = require("node:assert/strict");
const { spawn } = require("node:child_process");
const { createHash } = require("node:crypto");
const { once } = require("node:events");
const fs = require("node:fs/promises");
const http = require("node:http");
const os = require("node:os");
const path = require("node:path");
const { chunk } = require("./pi-acp-isolation.cjs");
const { prepareAdapter } = require("./pi-acp-native.cjs");

const first = "Use the workspace value JUNIPER-41.\n";
const second = "Use the workspace value COBALT-82.\n";
const revision = text => createHash("sha256").update(text).digest("hex").slice(0, 12);
const test = "ai::agent_sdk::driver::harness::acp::attended::tests::shared_context_reaches_independent_pi_conversations";

async function main() {
  const root = await fs.realpath(await fs.mkdtemp(path.join(os.tmpdir(), "warp-pi-context-")));
  const source = path.join(root, "project-instructions.md");
  const alphaStarted = Promise.withResolvers();
  const betaUpdated = Promise.withResolvers();
  const counts = { alpha: 0, beta: 0 };
  const errors = [];
  async function respond(req, res) {
    const match = /^\/(alpha|beta)\/v1\/chat\/completions$/.exec(req.url);
    assert.ok(match && req.method === "POST", "unexpected model route");
    const label = match[1];
    const call = ++counts[label];
    assert.ok(call <= 2, "unexpected extra model request");
    const parts = [];
    for await (const part of req) parts.push(part);
    const { messages } = JSON.parse(Buffer.concat(parts).toString());
    const body = JSON.stringify(messages);
    const expected = label === "beta" && call === 2 ? second : first;
    const task = label === "alpha" ? "alpha-private-task"
      : call === 1 ? "beta-private-first-task" : "beta-private-second-task";
    const user = messages.filter(message => message.role === "user")
      .map(message => JSON.stringify(message.content)).join("\n");
    assert.ok(user.includes(task) && user.includes(expected.trim()) && user.includes(revision(expected)),
      label + " missing pinned instructions in user message");
    assert.ok(!body.includes((expected === first ? second : first).trim()), label + " mixed revisions");
    assert.ok(!body.includes(label === "alpha" ? "beta-private" : "alpha-private"), label + " leaked sibling transcript");

    if (label === "alpha" && call === 1) {
      alphaStarted.resolve();
      await betaUpdated.promise;
    } else if (label === "beta" && call === 1) {
      await alphaStarted.promise;
    } else if (label === "beta") {
      assert.ok(!body.includes("beta-private-first"), "new Beta conversation inherited previous turn");
      betaUpdated.resolve();
    } else {
      assert.ok(body.includes("alpha-private-readback"), "missing Alpha's own tool result");
    }
    console.log(label, "request", call, "context", revision(expected), expected.trim());
    res.writeHead(200, { "Content-Type": "text/event-stream" });
    if (label === "alpha" && call === 1) {
      const tool = { index: 0, id: "alpha-private-read", type: "function",
        function: { name: "read", arguments: JSON.stringify({path: "evidence.txt"}) } };
      res.write("data: " + JSON.stringify({ id: "chatcmpl-context", object: "chat.completion.chunk",
        model: "offline-test", choices: [{ index: 0, delta: { role: "assistant", tool_calls: [tool] },
          finish_reason: null }] }) + "\n\n");
      chunk(res, "", "tool_calls");
    } else {
      chunk(res, task + "-reply");
      chunk(res, "", "stop");
    }
    res.end("data: [DONE]\n\n");
  }
  const server = http.createServer((req, res) => {
    respond(req, res).catch(error => {
      errors.push(error);
      console.error(error.message);
      res.writeHead(400).end();
    });
  });
  try {
    server.listen(0, "127.0.0.1");
    await once(server, "listening");
    const adapter = await prepareAdapter(root, ["alpha", "beta"], server.address().port, false);
    await fs.writeFile(source, first);
    await fs.writeFile(path.join(root, "next-instructions.md"), second);
    await fs.writeFile(path.join(root, "alpha", "evidence.txt"), "alpha-private-readback");
    const child = spawn("cargo", ["test", "--offline", "-p", "warp", "--lib", "--features", "gui",
      test, "--", "--exact", "--ignored", "--nocapture"], {
      cwd: path.resolve(__dirname, "../.."), stdio: "inherit",
      env: { ...process.env, WARP_PI_FIXTURE_ADAPTER: adapter, WARP_PI_PROJECT_INSTRUCTIONS: source },
    });
    const [exitCode] = await once(child, "close");
    assert.deepEqual(errors, []);
    assert.equal(exitCode, 0, "Warp conversation test failed");
    assert.deepEqual(counts, { alpha: 2, beta: 2 });
    console.log("PASS: pinned revisions, native conversation labels, and sibling isolation");
  } finally {
    server.closeAllConnections();
    server.close();
    await fs.rm(root, { recursive: true, force: true, maxRetries: 5 });
  }
}
main().catch(error => { console.error(error); process.exitCode = 1; });
