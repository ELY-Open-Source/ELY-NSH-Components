import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2531 ReasoningCollapse: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2531" } });
  await measure(app, "2531 ReasoningCollapse mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2531 REASONINGCOLLAPSE");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
