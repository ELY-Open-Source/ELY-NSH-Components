import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0206 WeekView: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0206" } });
  await measure(app, "0206 WeekView mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0206 WEEKVIEW");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
