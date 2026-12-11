import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2187 PipeFlow: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2187" } });
  await measure(app, "2187 PipeFlow mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2187 PIPEFLOW");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
