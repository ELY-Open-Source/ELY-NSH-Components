import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2179 FpsCounter: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2179" } });
  await measure(app, "2179 FpsCounter mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2179 FPSCOUNTER");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
