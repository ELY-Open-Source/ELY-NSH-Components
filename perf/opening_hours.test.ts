import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1812 OpeningHours: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1812" } });
  await measure(app, "1812 OpeningHours mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1812 OPENINGHOURS");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
