import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2610 TriggerNode: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2610" } });
  await measure(app, "2610 TriggerNode mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2610 TRIGGERNODE");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
