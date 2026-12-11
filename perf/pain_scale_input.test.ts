import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0868 PainScaleInput: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0868" } });
  await measure(app, "0868 PainScaleInput mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0868 PAINSCALEINPUT");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
