import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0226 SankeyChart: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0226" } });
  await measure(app, "0226 SankeyChart mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0226 SANKEYCHART");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
