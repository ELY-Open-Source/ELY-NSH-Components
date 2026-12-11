import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0092 AspectRatio: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0092" } });
  await measure(app, "0092 AspectRatio mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0092 ASPECTRATIO");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
