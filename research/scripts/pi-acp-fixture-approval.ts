// Loaded only into the temporary Pi home created by the approval probe.
import type { ExtensionAPI } from "@earendil-works/pi-coding-agent";

export default function (pi: ExtensionAPI) {
  pi.on("tool_call", async (event, ctx) => {
    if (event.toolName !== "write" || event.input.path !== "marker.txt") {
      return { block: true, reason: "Outside this fixture" };
    }
    if (!(await ctx.ui.confirm("Fixture write", "Create marker.txt in this pane's temporary directory?"))) {
      return { block: true, reason: "Fixture write declined" };
    }
  });
}
