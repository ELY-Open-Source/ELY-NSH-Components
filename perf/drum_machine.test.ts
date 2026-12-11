import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1320 DrumMachine: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1320" } });
  await measure(app, "1320 DrumMachine mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1320 DRUMMACHINE");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
