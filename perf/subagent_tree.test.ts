import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2551 SubagentTree: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2551" } });
  await measure(app, "2551 SubagentTree mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2551 SUBAGENTTREE");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
