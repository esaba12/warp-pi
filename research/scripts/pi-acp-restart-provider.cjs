// Run with the pinned Node and an empty fixture directory for the desktop restart check.
const { once } = require("node:events");
const fs = require("node:fs/promises");
const http = require("node:http");
const path = require("node:path");
const { chunk } = require("./pi-acp-isolation.cjs");
const { prepareAdapter } = require("./pi-acp-native.cjs");

const tasks = {
  alpha: "Alpha restart task",
  beta: "Beta restart task",
  write: "Interrupt fixture write",
  complete: "Complete fixture write",
};

function writeCall(response) {
  const tool = {
    index: 0,
    id: "restart-fixture-write",
    type: "function",
    function: {
      name: "write",
      arguments: JSON.stringify({
        path: "beta-private-marker.txt",
        content: "restart-fixture-effect",
      }),
    },
  };
  const event = {
    id: "chatcmpl-fixture",
    object: "chat.completion.chunk",
    model: "offline-test",
    choices: [{ index: 0, delta: { role: "assistant", tool_calls: [tool] }, finish_reason: null }],
  };
  response.write("data: " + JSON.stringify(event) + "\n\n");
  chunk(response, "", "tool_calls");
}

async function main() {
  const root = await fs.realpath(process.argv[2]);
  const counts = { alpha: 0, beta: 0 };
  const server = http.createServer(async (request, response) => {
    const label = request.url.split("/")[1];
    if (request.method !== "POST" || !Object.hasOwn(counts, label) ||
        request.url !== '/' + label + '/v1/chat/completions') {
      response.writeHead(404).end();
      return;
    }
    try {
      const parts = [];
      for await (const part of request) parts.push(part);
      const { messages } = JSON.parse(Buffer.concat(parts));
      const count = ++counts[label];
      const users = messages.filter(message => message.role === "user").map(message =>
        typeof message.content === "string" ? message.content :
          message.content.map(part => part.text).filter(Boolean).join("\n")
      );
      await fs.appendFile(path.join(root, "requests.jsonl"), JSON.stringify({
        label, count, users,
      }) + "\n");
      response.writeHead(200, { "Content-Type": "text/event-stream" });
      if (label === "beta" && count === 1) {
        chunk(response, "Beta streaming checkpoint");
        return;
      }
      const lastMessage = messages.at(-1);
      if (label === "beta" && users.at(-1)?.trim() === tasks.complete) {
        if (lastMessage?.role === "tool") {
          chunk(response, "Fixture write complete");
          chunk(response, "", "stop");
        } else {
          writeCall(response);
        }
      } else if (label === "beta" && users.at(-1)?.trim() === tasks.write) {
        writeCall(response);
      } else {
        chunk(response, label + " reply " + count);
        chunk(response, "", "stop");
      }
      response.end("data: [DONE]\n\n");
    } catch (error) {
      console.error(error);
      response.destroy(error);
    }
  });
  try {
    server.listen(0, "127.0.0.1");
    await once(server, "listening");
    const wrapper = await prepareAdapter(root, Object.keys(counts), server.address().port, false);
    for (const label of Object.keys(counts)) {
      await fs.mkdir(path.join(root, label, "agent", "extensions"), { recursive: true });
      await fs.copyFile(path.join(__dirname, "pi-acp-interrupt-write.ts"),
        path.join(root, label, "agent", "extensions", "interrupt.ts"));
    }
    console.log(wrapper);
    await Promise.race([once(process, "SIGINT"), once(process, "SIGTERM")]);
  } finally {
    server.closeAllConnections();
    server.close();
  }
}

module.exports = { tasks };
if (require.main === module) main().catch(error => { console.error(error); process.exitCode = 1; });
