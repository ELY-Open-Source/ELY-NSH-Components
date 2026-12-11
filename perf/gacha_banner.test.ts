import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2153 GachaBanner: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2153" } });
  await measure(app, "2153 GachaBanner mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2153 GACHABANNER");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
