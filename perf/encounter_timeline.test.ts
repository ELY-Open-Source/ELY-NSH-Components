import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0856 EncounterTimeline: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0856" } });
  await measure(app, "0856 EncounterTimeline theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
