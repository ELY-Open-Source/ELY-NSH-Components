import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1421 StabilizePanel: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1421" } });
  await measure(app, "1421 StabilizePanel mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1421 STABILIZEPANEL");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
