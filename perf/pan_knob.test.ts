import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1294 PanKnob: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1294" } });
  await measure(app, "1294 PanKnob theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
