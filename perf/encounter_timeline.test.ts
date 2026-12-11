import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0856 EncounterTimeline: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0856" } });
  await measure(app, "0856 EncounterTimeline mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0856 ENCOUNTERTIMELINE");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
