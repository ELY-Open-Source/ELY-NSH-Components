import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1648 HomeWorkShortcuts: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1648" } });
  await measure(app, "1648 HomeWorkShortcuts mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1648 HOMEWORKSHORTCUTS");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
