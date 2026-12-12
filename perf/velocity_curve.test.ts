import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1324 VelocityCurve: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1324" } });
  await measure(app, "1324 VelocityCurve theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
