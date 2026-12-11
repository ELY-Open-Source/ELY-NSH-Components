import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2054 EditorialWorkflow: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2054" } });
  await measure(app, "2054 EditorialWorkflow mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2054 EDITORIALWORKFLOW");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
