import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1909 EventCard: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1909" } });
  await measure(app, "1909 EventCard mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1909 EVENTCARD");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
