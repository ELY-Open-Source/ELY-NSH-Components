import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1454 LevelIndicator: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1454" } });
  await measure(app, "1454 LevelIndicator mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1454 LEVELINDICATOR");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
