import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2292 ModelPrediction: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2292" } });
  await measure(app, "2292 ModelPrediction mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2292 MODELPREDICTION");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
