import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1639 LaneGuidance: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1639" } });
  await measure(app, "1639 LaneGuidance mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1639 LANEGUIDANCE");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
