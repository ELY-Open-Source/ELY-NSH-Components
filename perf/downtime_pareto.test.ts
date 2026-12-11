import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2207 DowntimePareto: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2207" } });
  await measure(app, "2207 DowntimePareto mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2207 DOWNTIMEPARETO");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
