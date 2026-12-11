import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1273 ArrangementView: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1273" } });
  await measure(app, "1273 ArrangementView mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1273 ARRANGEMENTVIEW");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
