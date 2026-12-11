import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0220 RadarChart: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0220" } });
  await measure(app, "0220 RadarChart mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0220 RADARCHART");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
