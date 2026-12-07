import { appendFile } from "node:fs/promises";
import { join } from "node:path";
import type { ExtensionAPI } from "@earendil-works/pi-coding-agent";

export default function (pi: ExtensionAPI) {
  pi.on("tool_result", async (event, ctx) => {
    if (event.toolName === "write" && event.input.path === "beta-private-marker.txt") {
      await appendFile(join(ctx.cwd, "write-count.txt"), "write\n");
      // Hold the real result after the filesystem change until the test interrupts the adapter.
      await ctx.ui.confirm("Fixture write completed", "Release the tool result?");
    }
  });
}
