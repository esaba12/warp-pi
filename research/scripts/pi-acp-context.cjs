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
  let longRequestBytes;
  async function respond(req, res) {
    const match = /^\/(alpha|beta)\/v1\/chat\/completions$/.exec(req.url);
    assert.ok(match && req.method === "POST", "unexpected model route");
    const label = match[1];
    const call = ++counts[label];
    assert.ok(call <= (label === "beta" ? 10 : 2), "unexpected extra model request");
    const parts = [];
    for await (const part of req) parts.push(part);
    const { messages, model } = JSON.parse(Buffer.concat(parts).toString());
    assert.equal(model, "offline-test");
    const body = JSON.stringify(messages);
    const expected = label === "beta" && call >= 2 ? second : first;
    const task = label === "alpha" ? "alpha-private-task"
      : ["beta-private-first-task", "beta-private-follow-up", "beta-private-recovered", "beta-private-interrupted", ...Array(4).fill("Continue the task from Warp conversation"), "continue", "beta-private-second-task"][call - 1];
    const user = messages.filter(message => message.role === "user")
      .map(message => JSON.stringify(message.content)).at(-1);
    assert.ok(user.includes(task) && user.includes(expected.trim()) && user.includes(revision(expected)),
      label + " missing pinned instructions in user message");
    const current = label === "beta" && (call >= 2 && call <= 4) ? user : body;
    assert.ok(!current.includes((expected === first ? second : first).trim()), label + " mixed revisions");
    assert.ok(!body.includes(label === "alpha" ? "beta-private" : "alpha-private"), label + " leaked sibling transcript");

    console.log(label, "request", call, "context", revision(expected), expected.trim());
    if (label === "alpha" && call === 1) {
      alphaStarted.resolve();
      await betaUpdated.promise;
    } else if (label === "beta" && call === 1) {
      await alphaStarted.promise;
    } else if (label === "beta" && call === 2) {
      assert.ok(messages.some(message => message.role === "assistant" &&
        JSON.stringify(message.content).includes("beta-private-ORCHID-73")), "missing Beta's earlier reply");
      assert.ok(body.includes("beta-private-first-task") && body.includes(first.trim()),
        "missing Beta's earlier user query");
    } else if (label === "beta" && call === 3) {
      for (const previous of ["beta-private-first-task", "beta-private-ORCHID-73", "beta-private-follow-up-reply"]) {
        assert.ok(body.includes(previous), "restored session missing " + previous);
      }
      assert.ok(!body.includes("beta-private-missing-transcript"), "failed recovery submitted a prompt");
    } else if (label === "beta" && call === 4) {
      longRequestBytes = Buffer.byteLength(body);
      assert.ok(body.includes("bulk-log-tail"), "missing long comparison transcript");
    } else if (label === "beta" && call >= 5 && call <= 8) {
      assert.equal(messages.filter(message => message.role === "user").length, 1);
      assert.ok(!messages.some(message => message.role === "assistant" || message.role === "tool"));
      assert.ok(user.includes("beta-private-first-task") && !body.includes("bulk-log-tail"));
      if (call === 5) {
        for (const fact of ["beta-private-ORCHID-73", "beta-private-marker.txt", "outcome is unknown"]) {
          assert.ok(user.includes(fact), "handoff omitted " + fact);
        }
        const bytes = Buffer.byteLength(body);
        assert.ok(bytes < longRequestBytes / 2, "handoff did not reduce model input");
        console.log("Message bytes (same-session, handoff):", longRequestBytes, bytes,
          "estimated tokens (4 bytes/token):", Math.ceil(longRequestBytes / 4), Math.ceil(bytes / 4));
      }
      if (call === 7) assert.ok(user.includes("streaming-checkpoint"));
      if (call === 8) assert.ok(user.includes("Inspect the workspace") && user.includes("Handoff fixture"));
    } else if (label === "beta" && call === 9) {
      assert.equal(messages.filter(message => message.role === "user").length, 2);
      assert.ok(body.includes("Continue the task from Warp conversation"));
    } else if (label === "beta" && call === 10) {
      betaUpdated.resolve();
      for (const stale of ["beta-private-first", "beta-private-ORCHID-73", "beta-private-follow-up", "beta-private-recovered", "beta-private-interrupted", first.trim()]) {
        assert.ok(!body.includes(stale), "new Beta conversation inherited " + stale);
      }
    } else if (label === "alpha") {
      assert.ok(body.includes("alpha-private-readback"), "missing Alpha's own tool result");
    }
    res.writeHead(200, { "Content-Type": "text/event-stream" });
    if (label === "beta" && call === 6) {
      chunk(res, "streaming-checkpoint");
      return;
    }
    if ((label === "alpha" && call === 1) || (label === "beta" && [4, 7].includes(call))) {
      const tool = label === "alpha" || call === 7
        ? { index: 0, id: label + "-private-read", type: "function",
            function: { name: "read", arguments: JSON.stringify({path: label === "alpha" ? "evidence.txt" : "handoff-read.txt"}) } }
        : { index: 0, id: "beta-private-write", type: "function",
            function: { name: "write", arguments: JSON.stringify({path: "beta-private-marker.txt", content: "beta-private-effect"}) } };
      res.write("data: " + JSON.stringify({ id: "chatcmpl-context", object: "chat.completion.chunk",
        model: "offline-test", choices: [{ index: 0, delta: { role: "assistant", tool_calls: [tool] },
          finish_reason: null }] }) + "\n\n");
      chunk(res, "", "tool_calls");
    } else {
      chunk(res, label === "beta" && call === 1 ? "beta-private-ORCHID-73 " + "long log entry ".repeat(4000) + "bulk-log-tail" : task + "-reply");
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
    const extensions = path.join(root, "beta", "agent", "extensions");
    await fs.mkdir(extensions);
    await fs.copyFile(path.join(__dirname, "pi-acp-interrupt-write.ts"), path.join(extensions, "interrupt-write.ts"));
    await fs.writeFile(source, first);
    await fs.writeFile(path.join(root, "next-instructions.md"), second);
    await fs.writeFile(path.join(root, "alpha", "evidence.txt"), "alpha-private-readback");
    const child = spawn("cargo", ["test", "--offline", "-p", "warp", "--lib", "--features", "gui",
      test, "--", "--exact", "--ignored"], {
      cwd: path.resolve(__dirname, "../.."), stdio: "inherit",
      env: { ...process.env, WARP_PI_FIXTURE_ADAPTER: adapter, WARP_PI_STATE_DIR: path.join(root, "state"), WARP_PI_PROJECT_INSTRUCTIONS: source },
    });
    const [exitCode] = await once(child, "close");
    assert.deepEqual(errors, []);
    assert.equal(exitCode, 0, "Warp conversation test failed");
    assert.deepEqual(counts, { alpha: 2, beta: 10 });
    assert.equal(await fs.readFile(path.join(root, "beta", "write-count.txt"), "utf8"), "write\n");
    console.log("PASS: compact handoffs from four states, interrupted write recorded once, idle adapter recovery, same-session history and revision labels, sibling isolation, and fresh-launch isolation");
  } finally {
    server.closeAllConnections();
    server.close();
    await fs.rm(root, { recursive: true, force: true, maxRetries: 5 });
  }
}
main().catch(error => { console.error(error); process.exitCode = 1; });
