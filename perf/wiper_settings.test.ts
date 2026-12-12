import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1682 WiperSettings: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1682" } });
  await measure(app, "1682 WiperSettings theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
