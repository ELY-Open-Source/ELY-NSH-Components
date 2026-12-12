import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1706 PlugAndCharge: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1706" } });
  await measure(app, "1706 PlugAndCharge theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
