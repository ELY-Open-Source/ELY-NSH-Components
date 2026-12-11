import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1747 SurgeIndicator: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1747" } });
  await measure(app, "1747 SurgeIndicator mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1747 SURGEINDICATOR");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
