import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0225 Treemap: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0225" } });
  await measure(app, "0225 Treemap mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0225 TREEMAP");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
