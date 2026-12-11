import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0124 FormSection: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0124" } });
  await measure(app, "0124 FormSection mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0124 FORMSECTION");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
