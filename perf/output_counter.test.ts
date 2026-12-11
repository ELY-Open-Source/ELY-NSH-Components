import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2226 OutputCounter: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2226" } });
  await measure(app, "2226 OutputCounter mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2226 OUTPUTCOUNTER");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
