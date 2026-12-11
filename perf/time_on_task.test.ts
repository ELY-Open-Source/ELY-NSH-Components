import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1032 TimeOnTask: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1032" } });
  await measure(app, "1032 TimeOnTask mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1032 TIMEONTASK");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
