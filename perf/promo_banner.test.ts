import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0668 PromoBanner: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0668" } });
  await measure(app, "0668 PromoBanner mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0668 PROMOBANNER");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
