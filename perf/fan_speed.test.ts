import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1507 FanSpeed: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1507" } });
  await measure(app, "1507 FanSpeed theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
