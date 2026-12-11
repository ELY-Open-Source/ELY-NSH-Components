import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2603 WorkflowCanvas: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2603" } });
  await measure(app, "2603 WorkflowCanvas mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2603 WORKFLOWCANVAS");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
