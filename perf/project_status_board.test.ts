import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1480 ProjectStatusBoard: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1480" } });
  await measure(app, "1480 ProjectStatusBoard mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1480 PROJECTSTATUSBOARD");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
