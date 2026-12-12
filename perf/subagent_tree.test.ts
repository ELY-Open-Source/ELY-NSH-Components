import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2551 SubagentTree: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2551" } });
  await measure(app, "2551 SubagentTree theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
