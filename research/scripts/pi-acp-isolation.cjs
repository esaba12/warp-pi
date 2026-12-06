// Run with the project-local Node installed for the E00 runtime probes.
const assert = require("node:assert/strict");
const { spawn } = require("node:child_process");
const { once } = require("node:events");
const fs = require("node:fs/promises");
const http = require("node:http");
const net = require("node:net");
const { randomBytes } = require("node:crypto");
const os = require("node:os");
const path = require("node:path");
const readline = require("node:readline");

const packages = path.resolve(__dirname, "../../.note/runtime-probe/node_modules");
const adapter = path.join(packages, "pi-acp/dist/index.js");
const pi = path.join(packages, "@earendil-works/pi-coding-agent/dist/bundle/cli.js");

function chunk(response, text, finish = null) {
  const event = {
    id: "chatcmpl-fixture",
    object: "chat.completion.chunk",
    model: "offline-test",
    choices: [{ index: 0, delta: { content: text }, finish_reason: finish }],
  };
  response.write("data: " + JSON.stringify(event) + "\n\n");
}

async function openTransport(home, env, children, warp) {
  if (!warp) {
    const child = spawn(process.execPath, [adapter], { cwd: home, env, stdio: ["pipe", "pipe", "inherit"] });
    children.push(child);
    return { child, input: child.stdin, output: child.stdout };
  }

  const token = randomBytes(32).toString("hex");
  const launch = path.join(home, "launch.json");
  const server = net.createServer();
  let socket;
  try {
    server.listen(0, "127.0.0.1");
    await once(server, "listening");
    await fs.writeFile(launch, JSON.stringify({
      endpoint: { Tcp: "127.0.0.1:" + server.address().port },
      token,
      agent: [process.execPath, adapter],
    }), { mode: 0o600 });
    const connected = once(server, "connection", { signal: AbortSignal.timeout(5000) });
    const child = spawn(warp, ["acp-bridge", "--launch-file", launch], {
      cwd: home, env, stdio: ["ignore", "ignore", "inherit"],
    });
    children.push(child);
    [socket] = await Promise.race([connected, once(child, "exit").then(([code]) => {
      throw new Error("Warp bridge exited before connecting: " + code);
    })]);
    let hello = "";
    while (!hello.includes("\n")) {
      const [bytes] = await once(socket, "data", { signal: AbortSignal.timeout(5000) });
      hello += bytes.toString("ascii");
      assert.ok(hello.length <= token.length + 1);
    }
    assert.equal(hello === token + "\n", true, "unexpected bridge token");
    socket.pause();
    socket.write("ok\n");
    return { child, input: socket, output: socket };
  } catch (error) {
    socket?.destroy();
    throw error;
  } finally {
    server.close();
  }
}

async function prepareAgent(root, label, port, approval) {
  const home = path.join(root, label);
  const config = path.join(home, "agent");
  await fs.mkdir(config, { recursive: true });
  const provider = {
    baseUrl: `http://127.0.0.1:${port}/${label}/v1`,
    api: "openai-completions",
    apiKey: "fixture",
    models: [{ id: "offline-test" }],
  };
  await fs.writeFile(path.join(config, "models.json"), JSON.stringify({ providers: { fixture: provider } }));
  if (approval) {
    await fs.mkdir(path.join(config, "extensions"));
    await fs.copyFile(path.join(__dirname, "pi-acp-fixture-approval.ts"),
      path.join(config, "extensions", "approval.ts"));
    await fs.writeFile(path.join(config, "settings.json"), JSON.stringify({ defaultTools: ["write"] }));
  }
  return { home, env: {
      PATH: path.dirname(process.execPath) + path.delimiter + process.env.PATH,
      HOME: home, TMPDIR: root, LANG: "C.UTF-8", PI_OFFLINE: "1", NODE_DISABLE_COMPILE_CACHE: "1",
      PI_CODING_AGENT_DIR: config,
      PI_CODING_AGENT_SESSION_DIR: path.join(home, "sessions"),
      PI_ACP_PI_COMMAND: pi,
  } };
}

async function openAgent(root, label, port, children, approval, warp) {
  const { home, env } = await prepareAgent(root, label, port, approval);
  const { child, input, output } = await openTransport(home, env, children, warp);
  const lines = readline.createInterface({ input: output })[Symbol.asyncIterator]();
  function send(method, params, id) {
    input.write(JSON.stringify({ jsonrpc: "2.0", id, method, params }) + "\n");
  }
  let sessionId;
  let streamed = "";
  async function until(accept) {
    while (true) {
      const { value, done } = await lines.next();
      assert.ok(!done, label + " closed before expected ACP message");
      const message = JSON.parse(value);
      if (message.method === "session/request_permission") {
        assert.equal(message.params.sessionId, sessionId);
        assert.ok(approval, "unexpected permission request");
        const outcome = await approval(message.params);
        if (outcome.outcome === "cancelled") send("session/cancel", { sessionId });
        input.write(JSON.stringify({ jsonrpc: "2.0", id: message.id, result: { outcome } }) + "\n");
      }
      if (message.method === "session/update") {
        assert.equal(message.params.sessionId, sessionId);
        const update = message.params.update;
        if (update.sessionUpdate === "agent_message_chunk" && update.content.type === "text") {
          streamed += update.content.text;
        }
      }
      if (accept(message)) return message;
    }
  }
  async function result(id) {
    const message = await until((m) => m.id === id);
    assert.ok(!message.error, JSON.stringify(message.error));
    return message.result;
  }
  send("initialize", { protocolVersion: 1, clientCapabilities: {} }, 1);
  assert.equal((await result(1)).protocolVersion, 1);
  send("session/new", { cwd: home, mcpServers: [] }, 2);
  sessionId = (await result(2)).sessionId;
  assert.ok(sessionId);
  return {
    sessionId, child, input, result,
    prompt() {
      send("session/prompt", { sessionId, prompt: [{ type: "text", text: "Reply with fixture text." }] }, 3);
    },
    waitForStart() { return until(() => streamed.includes(label + "-started")); },
    cancel() { send("session/cancel", { sessionId }); },
    text() { return streamed; },
  };
}

async function main() {
  const streams = new Map();
  const server = http.createServer((req, res) => {
    const match = /^\/(alpha|beta)\/v1\/chat\/completions$/.exec(req.url);
    if (!match || req.method !== "POST" || streams.has(match[1])) {
      res.writeHead(400).end();
      return;
    }
    req.resume();
    streams.set(match[1], res);
    res.writeHead(200, { "Content-Type": "text/event-stream" });
    chunk(res, match[1] + "-started");
  });
  const children = [];
  const root = await fs.mkdtemp(path.join(os.tmpdir(), "warp-pi-isolation-"));
  let timer;
  try {
    server.listen(0, "127.0.0.1");
    await once(server, "listening");
    async function exercise() {
      const port = server.address().port;
      const a = await openAgent(root, "alpha", port, children);
      const b = await openAgent(root, "beta", port, children);
      assert.notEqual(a.sessionId, b.sessionId);
      a.prompt();
      b.prompt();
      await Promise.all([a.waitForStart(), b.waitForStart()]);
      a.cancel();
      assert.equal((await a.result(3)).stopReason, "cancelled");
      const response = streams.get("beta");
      chunk(response, " beta-finished");
      chunk(response, "", "stop");
      response.end("data: [DONE]\n\n");
      assert.equal((await b.result(3)).stopReason, "end_turn");
      assert.match(b.text(), /beta-finished/);
      assert.doesNotMatch(a.text(), /beta-/);
      assert.doesNotMatch(b.text(), /alpha-/);
      await Promise.all(children.map(async (child) => {
        const closed = once(child, "close");
        child.stdin.end();
        assert.deepEqual(await closed, [0, null]);
      }));
    }
    await Promise.race([exercise(), new Promise((_, reject) => {
      timer = setTimeout(() => reject(new Error("two-agent fixture timed out")), 30000);
    })]);
  } finally {
    clearTimeout(timer);
    for (const child of children) {
      if (child.exitCode === null && child.signalCode === null) child.kill();
    }
    server.closeAllConnections();
    server.close();
    await fs.rm(root, { recursive: true, force: true, maxRetries: 5 });
  }
  console.log("PASS: both agents streamed, alpha cancelled, beta finished, both adapters exited cleanly.");
}
module.exports = { openAgent, prepareAgent, adapter, chunk };
if (require.main === module) {
  main().catch((error) => { console.error(error); process.exitCode = 1; });
}
