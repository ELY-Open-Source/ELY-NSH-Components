import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1569 WaterUsage: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1569" } });
  await measure(app, "1569 WaterUsage mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1569 WATERUSAGE");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
