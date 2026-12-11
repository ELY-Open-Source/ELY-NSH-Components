import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0617 HeroBanner: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0617" } });
  await measure(app, "0617 HeroBanner mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0617 HEROBANNER");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
