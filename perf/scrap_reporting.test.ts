import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2236 ScrapReporting: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2236" } });
  await measure(app, "2236 ScrapReporting mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2236 SCRAPREPORTING");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
