import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0896 PillReminder: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0896" } });
  await measure(app, "0896 PillReminder mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0896 PILLREMINDER");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
