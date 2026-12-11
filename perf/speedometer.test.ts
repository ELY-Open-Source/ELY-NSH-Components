import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1615 Speedometer: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1615" } });
  await measure(app, "1615 Speedometer mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1615 SPEEDOMETER");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
