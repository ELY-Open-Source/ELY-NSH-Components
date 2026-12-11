import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1707 Supercharge: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1707" } });
  await measure(app, "1707 Supercharge mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1707 SUPERCHARGE");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
