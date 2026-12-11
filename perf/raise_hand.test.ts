import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0952 RaiseHand: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0952" } });
  await measure(app, "0952 RaiseHand mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0952 RAISEHAND");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
