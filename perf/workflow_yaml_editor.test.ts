import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1195 WorkflowYamlEditor: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1195" } });
  await measure(app, "1195 WorkflowYamlEditor mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1195 WORKFLOWYAMLEDITOR");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
