import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1623 LaneKeepVisual: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1623" } });
  await measure(app, "1623 LaneKeepVisual mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1623 LANEKEEPVISUAL");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
