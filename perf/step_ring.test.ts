import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0913 StepRing: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0913" } });
  await measure(app, "0913 StepRing theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
