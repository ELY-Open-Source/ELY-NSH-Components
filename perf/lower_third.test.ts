import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1418 LowerThird: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1418" } });
  await measure(app, "1418 LowerThird mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1418 LOWERTHIRD");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
