import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0084 Indicator: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0084" } });
  await measure(app, "0084 Indicator mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0084 INDICATOR");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
