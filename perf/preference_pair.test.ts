import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2599 PreferencePair: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2599" } });
  await measure(app, "2599 PreferencePair mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2599 PREFERENCEPAIR");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
