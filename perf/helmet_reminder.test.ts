import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1785 HelmetReminder: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1785" } });
  await measure(app, "1785 HelmetReminder mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1785 HELMETREMINDER");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
