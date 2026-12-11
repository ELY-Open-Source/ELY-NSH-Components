import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0178 Spotlight: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0178" } });
  await measure(app, "0178 Spotlight mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0178 SPOTLIGHT");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
